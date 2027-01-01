//! Resolution effects whose followups depend on legal choices or actual outcomes.
use super::shield_harness::{DestructionCause, DestructionReplacements};
use super::*;
use crate::cards::{CostAction, CostMatch};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// The attempted destruction is prevented before a simultaneous movement.
    /// Redirected destinations remain destruction; prevented moves do not.
    pub(super) fn destroy_targets_outcome(&mut self, targets: &[BoundTarget]) -> Vec<ZoneChange> {
        self.destroy_objects_outcome(Self::destruction_targets(targets))
    }

    pub(super) fn destruction_targets(
        targets: &[BoundTarget],
    ) -> impl Iterator<Item = ObjectRef> + '_ {
        targets.iter().filter_map(|bound| {
            let (Target::Card(id), Some(object)) = (bound.target, bound.object) else {
                return None;
            };
            (object.card == id).then_some(object)
        })
    }

    pub(super) fn destroy_objects_outcome(
        &mut self,
        objects: impl IntoIterator<Item = ObjectRef>,
    ) -> Vec<ZoneChange> {
        let (mut events, observers) = self.destroy_objects_batch(objects);
        self.finish_zone_events(&events, &observers);
        events.retain(|event| event.sacrificed_by.is_none());
        events
    }

    pub(super) fn destroy_random_opposing_permanent_with_counter(
        &mut self,
        controller: Player,
        kind: CounterKind,
    ) {
        let query = self.characteristic_query();
        let eligible: Vec<_> =
            live_counters::permanents_with_counter(self, controller.other(), kind)
                .filter(|object| {
                    !query
                        .keywords(object.card)
                        .contains(Keywords::INDESTRUCTIBLE)
                })
                .collect();
        if !eligible.is_empty() {
            let index = self.state.rng.below(eligible.len() as u64) as usize;
            self.destroy_objects_outcome(std::iter::once(eligible[index]));
        }
    }

    pub(super) fn destroy_random_creature_that_attacked_this_turn(&mut self) {
        let eligible: Vec<_> = self.creatures_that_attacked_this_turn().collect();
        if !eligible.is_empty() {
            let index = self.state.rng.below(eligible.len() as u64) as usize;
            self.destroy_objects_outcome(std::iter::once(eligible[index]));
        }
    }

    pub(super) fn destroy_objects_batch(
        &mut self,
        objects: impl IntoIterator<Item = ObjectRef>,
    ) -> (Vec<ZoneChange>, Vec<ObjectView>) {
        let ids = self.destruction_ids(objects);
        self.destroy_ids_batch(ids)
    }

    pub(super) fn destroy_without_regeneration(&mut self, targets: &[BoundTarget]) {
        self.destroy_objects_without_regeneration(Self::destruction_targets(targets));
    }
    pub(super) fn destroy_objects_without_regeneration(
        &mut self,
        objects: impl IntoIterator<Item = ObjectRef>,
    ) {
        let ids = self.destruction_ids(objects);
        let (events, observers) =
            self.destroy_ids_with_cause(ids, DestructionCause::EffectWithoutRegeneration);
        self.finish_zone_events(&events, &observers);
    }

    fn destruction_ids(&self, objects: impl IntoIterator<Item = ObjectRef>) -> Vec<CardId> {
        let objects = objects.into_iter();
        let multiple = objects.size_hint().1.is_none_or(|maximum| maximum > 1);
        let mut ids = Vec::new();
        let mut seen = linear::IdSet::default();
        for object in objects {
            let id = object.card;
            if self.on_battlefield(id)
                && self.object_ref(id) == object
                && (!multiple || seen.insert(u128::from(id)))
            {
                ids.push(id);
            }
        }
        ids
    }

    pub(super) fn destroy_ids_batch(
        &mut self,
        ids: Vec<CardId>,
    ) -> (Vec<ZoneChange>, Vec<ObjectView>) {
        self.destroy_ids_with_cause(ids, DestructionCause::Effect)
    }

    fn destroy_ids_with_cause(
        &mut self,
        mut ids: Vec<CardId>,
        cause: DestructionCause,
    ) -> (Vec<ZoneChange>, Vec<ObjectView>) {
        let mut replacements = DestructionReplacements::default();
        ids.retain(|&id| !self.replace_destruction(id, cause, &mut replacements));
        let observers = self.death_trigger_sources();
        let events = self.move_destruction_batch(ids, &replacements, [None; 2]);
        if !replacements.attachments.is_empty() {
            self.food_sacrifice_triggers(&events, &observers);
        }
        (events, observers)
    }

    pub(super) fn destroy_target_players_creatures_remember_power(
        &mut self,
        item: &SpellView,
        group: u16,
    ) {
        let Some(player) = item.targets.iter().find_map(|bound| match bound.target {
            Target::Player(player) if bound.group == group => Some(player),
            _ => None,
        }) else {
            return;
        };
        let query = self.characteristic_query();
        let cohort: legality_work::Rows<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let id = index as CardId;
                (object.zone == Zone::Battlefield
                    && object.controller == player
                    && ability_world::CharacteristicWorld::kinds(&query, id) & 1 != 0)
                    .then(|| (query.object_ref(id), None))
            })
            .collect();
        let ids = cohort.iter().map(|(object, _)| object.card).collect();
        self.state
            .active_resolution_mut()
            .facts
            .get_or_insert_with(Default::default)
            .creature_destruction_power = Some(Box::new(programs::CreatureDestructionPower {
            player,
            cohort,
        }));
        let (events, observers) = self.destroy_ids_batch(ids);
        self.finish_zone_events(&events, &observers);
    }

    pub(super) fn remember_affected_creatures_departing(&mut self, events: &[ZoneChange]) {
        let Some(capture) = self
            .state
            .resolving
            .as_mut()
            .and_then(|resolution| resolution.facts.as_mut())
            .and_then(|facts| facts.creature_destruction_power.as_mut())
        else {
            return;
        };
        let cohort = capture.cohort.as_mut_slice();
        for event in legality_work::rows(events) {
            if event.moved
                && event.before.zone == Zone::Battlefield
                && let Ok(index) =
                    cohort.binary_search_by_key(&event.before.reference, |(object, _)| {
                        legality_work::charge(1);
                        *object
                    })
            {
                cohort[index].1 = Some(event.before.power);
            }
        }
    }

    pub(super) fn damage_player_by_remembered_creature_power(&mut self, item: &SpellView) {
        let Some(capture) = self
            .state
            .active_resolution_mut()
            .facts
            .as_mut()
            .and_then(|facts| facts.creature_destruction_power.take())
        else {
            return;
        };
        let live = self.characteristic_query().with_stat_provider_index();
        let total = capture
            .cohort
            .into_iter()
            .map(|(object, departure_power)| {
                if self.on_battlefield(object.card) && self.object_ref(object.card) == object {
                    live.stats(object.card).power
                } else {
                    departure_power.unwrap_or(0)
                }
            })
            .try_fold(0_i128, i128::checked_add)
            .capacity("combined creature power exhausted");
        if total > 0 {
            self.apply_damage_batch(&[DamageEvent {
                preventable: true,
                source: self.program_damage_source(item),
                target: Target::Player(capture.player),
                amount: total,
                combat: false,
            }]);
        }
    }

    pub(super) fn destroy_targets_remember_copies(&mut self, item: &SpellView, minimum_x: u32) {
        self.state.active_resolution_mut().remembered_copy_recipes = None;
        if item.x.unwrap_or(0) < minimum_x {
            self.destroy_targets_outcome(&item.targets);
            return;
        }
        let copies: std::collections::BTreeMap<_, _> = Self::destruction_targets(&item.targets)
            .filter(|&object| {
                self.on_battlefield(object.card) && self.object_ref(object.card) == object
            })
            .map(|object| (object, self.copiable_recipe(object)))
            .collect();
        let (events, observers) =
            self.destroy_objects_batch(Self::destruction_targets(&item.targets));
        let recipes: Vec<_> = events
            .iter()
            .filter(|event| event.moved && event.sacrificed_by.is_none())
            .filter_map(|event| copies.get(&event.before.reference).copied())
            .collect();
        // Linked returns can suspend resolution before the creation instruction.
        self.state.active_resolution_mut().remembered_copy_recipes =
            (!recipes.is_empty()).then(|| recipes.into());
        self.finish_zone_events(&events, &observers);
    }

    pub(super) fn destroy_permanents_except_remembered(&mut self, kinds: u16) {
        let entrants = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .remembered_objects
            .as_ref()
            .map(|objects| {
                objects
                    .iter()
                    .copied()
                    .collect::<std::collections::HashSet<_>>()
            });
        let targets = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                let reference = self.object_ref(id);
                (object.zone == Zone::Battlefield
                    && (kinds == 0 || self.current_kinds(id) & kinds != 0)
                    && entrants
                        .as_ref()
                        .is_none_or(|entrants| !entrants.contains(&reference)))
                .then_some(reference)
            })
            .collect::<Vec<_>>();
        self.destroy_objects_outcome(targets);
    }

    pub(super) fn destroy_targets_remember_creature_cards(&mut self, item: &SpellView) {
        let (events, observers) =
            self.destroy_objects_batch(Self::destruction_targets(&item.targets));
        let cards: Vec<_> = events
            .iter()
            .filter(|event| {
                event.moved
                    && event.sacrificed_by.is_none()
                    && event.destination == Zone::Graveyard
                    && event.was_card
            })
            .flat_map(ZoneChange::objects_after)
            .filter(|object| self.current_kinds(object.card) & 1 != 0)
            .collect();
        self.state.active_resolution_mut().remembered_objects =
            (!cards.is_empty()).then(|| cards.into());
        // An exile-until return can pause resolution here for its own entry choices.
        self.finish_zone_events(&events, &observers);
    }

    pub(super) fn return_remembered_cards_for_own_end_step(&mut self, item: &SpellView) {
        let Some(cards) = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .remembered_objects
            .take()
        else {
            return;
        };
        let moves = cards
            .iter()
            .copied()
            .filter_map(|object| {
                let card = &self.state.objects[object.card as usize];
                if card.zone != Zone::Graveyard
                    || self.object_ref(object.card) != object
                    || !card.is_card()
                {
                    return None;
                }
                let mut movement = self.entry_move(object.card, Zone::Battlefield, false);
                movement.controller = item.controller;
                Some(movement)
            })
            .collect();
        self.stage_entries_with_cleanup(
            moves,
            item,
            entries::EntryCleanup::Token {
                cleanup: temporary_tokens::TokenCleanup::OwnEndStepSacrifice,
                death_trigger: None,
            },
        );
    }

    pub(super) fn destroy_targets_unless_greater_creature_power(&mut self, item: &SpellView) {
        if item.targets.is_empty() {
            return;
        }
        let query = self.characteristic_query();
        let greatest = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|&(id, object)| {
                object.zone == Zone::Battlefield && self.is_creature(id as CardId)
            })
            .map(|(id, _)| query.stats(id as CardId).power)
            .max();
        let targets = item
            .targets
            .iter()
            .filter_map(|bound| {
                let object = bound.object?;
                if !self.same_target_object(*bound) || !self.on_battlefield(object.card) {
                    return None;
                }
                let power = if self.is_creature(object.card) {
                    query.stats(object.card).power
                } else {
                    // CR 107.2 and 208.3: a noncreature's power is unavailable.
                    0
                };
                greatest
                    .is_none_or(|greatest| greatest <= power)
                    .then_some(object)
            })
            .collect::<Vec<_>>();
        self.destroy_objects_outcome(targets);
    }

    pub(super) fn destroy_permanents_of_type(&mut self, kind: PermanentType) {
        let query = self.characteristic_query();
        let objects: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && ability_world::CharacteristicWorld::kinds(&query, id) & kind.mask() != 0)
                    .then(|| self.object_ref(id))
            })
            .collect();
        self.destroy_objects_outcome(objects);
    }

    pub(super) fn destroy_creatures_by_stats(&mut self, matches_stats: impl Fn(Stats) -> bool) {
        // Read all characteristics before any creature leaves the battlefield.
        let query = self.characteristic_query();
        let objects = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && self.is_creature(id)
                    && matches_stats(query.stats(id)))
                .then(|| self.object_ref(id))
            })
            .collect::<Vec<_>>();
        self.destroy_objects_outcome(objects);
    }

    pub(super) fn destroy_other_damaged_creatures(&mut self, source: Option<ObjectRef>) {
        let objects = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                if object.zone != Zone::Battlefield
                    || !object.damaged_this_turn
                    || !self.is_creature(id)
                {
                    return None;
                }
                let reference = self.object_ref(id);
                (Some(reference) != source).then_some(reference)
            })
            .collect::<Vec<_>>();
        self.destroy_objects_outcome(objects);
    }

    pub(super) fn destroy_creatures_except(&mut self, excluded: u16, subtype: Option<&str>) {
        use ability_world::CharacteristicWorld;
        // Sample all live types before attempting one simultaneous destruction.
        let query = self.characteristic_query();
        let objects = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && query.kinds(id) & 1 != 0
                    && query.kinds(id) & excluded == 0
                    && subtype
                        .is_none_or(|name| !query.subtypes(id).has(query.definition(id), name)))
                .then(|| self.object_ref(id))
            })
            .collect::<Vec<_>>();
        self.destroy_objects_outcome(objects);
    }

    pub(super) fn destroy_creatures_by_legendary_status(&mut self, legendary: bool) {
        use ability_world::CharacteristicWorld;
        let world = self.characteristic_query();
        let objects = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && world.kinds(id) & 1 != 0
                    && world.legendary(id) == legendary)
                    .then(|| world.reference(id))
            })
            .collect::<Vec<_>>();
        self.destroy_objects_outcome(objects);
    }

    pub(super) fn destroy_creatures_recording_graveyard(
        &mut self,
        maximum_toughness: Option<i128>,
        remember: bool,
        owner: Option<Player>,
    ) {
        // Freeze the full group before any destruction changes derived toughness.
        let query = self.characteristic_query();
        let ids = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && self.is_creature(id)
                    && maximum_toughness.is_none_or(|maximum| query.stats(id).toughness <= maximum))
                .then_some(id)
            })
            .collect::<Vec<_>>();
        let (events, observers) = self.destroy_ids_batch(ids);
        if remember {
            let mut receipts: Vec<_> = events
                .iter()
                .filter(|event| {
                    event.moved
                        && event.sacrificed_by.is_none()
                        && event.was_card
                        && event.destination == Zone::Graveyard
                })
                .flat_map(ZoneChange::objects_after)
                .filter(|object| {
                    let card = &self.state.objects[object.card as usize];
                    card.card.is_creature() && owner.is_none_or(|owner| card.owner == owner)
                })
                .collect();
            receipts.sort_unstable();
            self.state.active_resolution_mut().remembered_objects =
                (!receipts.is_empty()).then(|| receipts.into());
        }
        self.finish_zone_events(&events, &observers);
    }

    pub(super) fn destroy_kinds_recording_controllers(&mut self, kinds: u16) {
        let permanents = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let id = index as CardId;
                (object.zone == Zone::Battlefield && self.current_kinds(id) & kinds != 0)
                    .then(|| self.object_ref(id))
            })
            .collect::<Vec<_>>();
        let (events, observers) = self.destroy_objects_batch(permanents);
        let mut counts = [0u64; 2];
        for event in events
            .iter()
            .filter(|event| event.moved && event.sacrificed_by.is_none())
        {
            counts[event.before.controller.index()] += 1;
        }
        self.remember_controller_counts(counts);
        self.finish_zone_events(&events, &observers);
    }

    pub(super) fn exile_targets_remember_controllers(&mut self, item: &SpellView) {
        let mut ids: Vec<_> = Self::destruction_targets(&item.targets)
            .filter(|&object| {
                self.on_battlefield(object.card) && self.object_ref(object.card) == object
            })
            .map(|object| object.card)
            .collect();
        let observers = self.death_trigger_sources();
        ids.sort_unstable();
        ids.dedup();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        let mut counts = [0; 2];
        for event in &events {
            if event.moved && event.destination == Zone::Exile {
                counts[event.before.controller.index()] += 1;
            }
        }
        self.remember_controller_counts(counts);
        self.finish_zone_events(&events, &observers);
    }

    pub(super) fn destroy_targets_remember_controllers(&mut self, item: &SpellView) {
        let mut counts = [0; 2];
        let mut objects = Vec::new();
        for object in Self::destruction_targets(&item.targets) {
            if self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && !objects.contains(&object)
            {
                objects.push(object);
                let controller = self.state.objects[object.card as usize].controller;
                counts[controller.index()] += 1;
            }
        }
        // Entry choices from an immediate linked return can suspend the second instruction.
        self.remember_controller_counts(counts);
        self.destroy_objects_outcome(objects);
    }

    pub(super) fn destroy_targets_remember_actual_controllers(&mut self, item: &SpellView) {
        let events = self.destroy_targets_outcome(&item.targets);
        let mut counts = [0; 2];
        for event in events {
            if event.moved && event.before.zone == Zone::Battlefield {
                counts[event.before.controller.index()] += 1;
            }
        }
        self.remember_controller_counts(counts);
    }

    pub(super) fn remember_controller_counts(&mut self, counts: [u64; 2]) {
        self.state
            .active_resolution_mut()
            .facts
            .get_or_insert_with(Default::default)
            .remembered_controller_counts = counts;
    }

    pub(super) fn take_remembered_controller_counts(&mut self) -> [u64; 2] {
        self.state
            .active_resolution_mut()
            .facts
            .as_mut()
            .map_or([0; 2], |facts| {
                std::mem::take(&mut facts.remembered_controller_counts)
            })
    }

    pub(super) fn create_tokens_for_remembered_controllers(&mut self, token: Card) {
        let counts = self.take_remembered_controller_counts();
        self.stage_simultaneous_token_groups(
            [self.state.active, self.state.active.other()].map(|player| {
                (
                    player,
                    TokenGroupView {
                        token,
                        amount: u128::from(counts[player.index()]),
                        tapped: false,
                    },
                )
            }),
            None,
        );
    }

    pub(super) fn opponent_sacrifice_else_discard(
        &mut self,
        item: &SpellView,
        any: &'static [CostMatch],
    ) -> bool {
        let source = item.source.or_rollback("sacrifice effect source").object;
        let filter = SacrificeFilter::ANY;
        let kind = EffectChoiceKind::FilteredCost {
            action: CostAction::Sacrifice,
            any,
        };
        let spec = AdditionalCost { kind, filter };
        let opponent = item.controller.other();
        let can_sacrifice = (0..self.state.objects.len()).any(|id| {
            self.additional_candidate(spec, opponent, source, self.object_ref(id as CardId))
        });
        self.start_effect_choice(
            item,
            if can_sacrifice {
                kind
            } else {
                EffectChoiceKind::Discard
            },
            PlayerSet::Opponent,
            filter,
            1,
            None,
        )
    }
}
