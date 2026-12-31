//! Copiable token exceptions, applied before later characteristic layers.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn copiable_recipe(&self, object: ObjectRef) -> CopyRecipe {
        if self.is_face_down(object) {
            return CopyRecipe::new(self.state.objects[object.card as usize].card);
        }
        let recipe = self
            .copy_recipe(object)
            .unwrap_or_else(|| CopyRecipe::new(self.state.objects[object.card as usize].card));
        if self.merged_permanent(object).is_some() {
            // A double-faced component can still turn, but a token copy of
            // the whole merged permanent has only the visible face.
            return recipe.with_faces(copies::CopyFaces::Single);
        }
        let faces = self.physical_copy_faces(object);
        if self
            .temporary_copy_row(object)
            .is_some_and(|row| !row.layers.is_empty())
        {
            recipe.with_copy_effect_faces(faces)
        } else {
            recipe.with_faces(faces)
        }
    }
    pub(super) fn recipe_for_last_equipped_creature(&self, item: &SpellView) -> Option<CopyRecipe> {
        let source = item.source?.object;
        if self.object_ref(source.card) == source
            && matches!(
                self.state.objects[source.card as usize].zone,
                Zone::Battlefield | Zone::PhasedOut
            )
        {
            return self
                .attached_permanent(item)
                .map(|card| self.copiable_recipe(self.object_ref(card)));
        }
        let event = item.event_object.as_deref()?;
        if self.on_battlefield(event.object.card)
            && self.object_ref(event.object.card) == event.object
        {
            return Some(self.copiable_recipe(event.object));
        }
        match event.facts {
            EventObjectFacts::Copiable(recipe) => Some(recipe),
            _ => None,
        }
    }

    pub(super) fn departing_attachment_copy_recipe(&self, object: ObjectRef) -> Option<CopyRecipe> {
        let state = &self.state;
        state
            .stack
            .iter()
            .chain(&state.pending_triggers)
            .chain(&state.ordering_triggers)
            .chain(state.resolving.iter().map(|r| &r.item))
            .chain(state.announcing.iter().map(|a| &a.item))
            .chain(state.activation_payment.iter().map(|p| &p.item))
            .chain(
                state
                    .mana_announcement_stack
                    .iter()
                    .flat_map(|frames| frames.iter())
                    .map(|frame| &frame.announcement.item),
            )
            .flat_map(SpellView::with_captured_copies)
            .any(|item| {
                item.attachment_reference(&state.objects) == Some(object)
                    && item.needs_copy_lki(Subject::Attached)
            })
            .then(|| self.copiable_recipe(object))
    }

    pub(super) fn recipe_for_subject(
        &self,
        item: &SpellView,
        subject: Subject,
    ) -> Option<CopyRecipe> {
        match subject {
            Subject::Source => {
                let source = item.source?;
                Some(
                    if self.on_battlefield(source.id) && self.object_ref(source.id) == source.object
                    {
                        self.copiable_recipe(source.object)
                    } else {
                        item.source_copy_recipe
                            .as_deref()
                            .copied()
                            .unwrap_or_else(|| CopyRecipe::new(source.card))
                    },
                )
            }
            Subject::Attached => {
                let attachment = item.attachment_reference(&self.state.objects)?;
                if self.object_ref(attachment.card) == attachment
                    && matches!(
                        self.state.objects[attachment.card as usize].zone,
                        Zone::Battlefield | Zone::PhasedOut
                    )
                {
                    return Some(self.copiable_recipe(attachment));
                }
                if let Some(&(object, recipe)) = item
                    .targeting_lki
                    .as_ref()
                    .and_then(|facts| facts.attached_copy.as_deref())
                    && object == attachment
                {
                    return Some(recipe);
                }
                let source = item.source?;
                if self.on_battlefield(source.id) && self.object_ref(source.id) == source.object {
                    return None;
                }
                let event = item.event_object.as_deref()?;
                match event.facts {
                    EventObjectFacts::Copiable(recipe)
                        if Some(event.object) == item.source_attachment =>
                    {
                        Some(recipe)
                    }
                    _ => None,
                }
            }
            Subject::Entering
            | Subject::Event
            | Subject::DamageDealer
            | Subject::DamageRecipient => {
                let object = item.event_subject(subject)?;
                if self.on_battlefield(object.card) && self.object_ref(object.card) == object {
                    return Some(self.copiable_recipe(object));
                }
                let event = item
                    .event_object
                    .as_ref()
                    .filter(|event| event.object == object)?;
                match event.facts {
                    EventObjectFacts::Copiable(recipe) => Some(recipe),
                    _ => None,
                }
            }
            Subject::Targets => item.targets.iter().find_map(|bound| {
                if self.same_target_object(*bound)
                    && let Target::Card(id) = bound.target
                {
                    Some(self.copiable_recipe(self.object_ref(id)))
                } else {
                    None
                }
            }),
        }
    }

    pub(super) fn capture_copiable_resolution_target(&mut self, object: ObjectRef) {
        let Some(index) = self
            .state
            .resolving
            .as_ref()
            .and_then(|resolution| resolution.facts.as_ref())
            .and_then(|facts| {
                facts
                    .copy_targets
                    .iter()
                    .position(|(target, _)| *target == object)
            })
        else {
            return;
        };
        let recipe = self.copiable_recipe(object);
        self.state
            .active_resolution_mut()
            .facts
            .as_mut()
            .or_rollback("facts")
            .copy_targets[index]
            .1 = Some(recipe);
    }

    pub(super) fn copiable_resolution_target(&self, item: &SpellView) -> Option<CopyRecipe> {
        let facts = self.state.resolving.as_ref()?.facts.as_ref()?;
        item.targets.iter().find_map(|bound| {
            let object = bound.object?;
            let saved = facts
                .copy_targets
                .iter()
                .find_map(|(target, recipe)| (*target == object).then_some(recipe))?;
            if self.on_battlefield(object.card) && self.object_ref(object.card) == object {
                Some(self.copiable_recipe(object))
            } else {
                *saved
            }
        })
    }
    pub(super) fn controls_planeswalker(&self, player: Player) -> bool {
        self.state.objects.iter().enumerate().any(|(id, object)| {
            object.zone == Zone::Battlefield
                && object.controller == player
                && self.current_kinds(id as CardId) & 64 != 0
        })
    }
    pub(super) fn queue_copy_end_step_abilities(&mut self) {
        let sources: Vec<_> = self
            .state
            .copy_recipes
            .as_ref()
            .into_iter()
            .flat_map(|r| r.iter())
            .filter(|r| {
                self.on_battlefield(r.object.card)
                    && self.object_ref(r.object.card) == r.object
                    && self.printed_abilities_available(r.object.card)
            })
            .map(|r| {
                (
                    r.object.card,
                    r.recipe
                        .exceptions
                        .sacrifice_abilities
                        .checked_add(r.recipe.exceptions.sacrifice_only_abilities)
                        .capacity("copy sacrifice abilities"),
                    r.recipe.exceptions.conditional_sacrifice_abilities,
                )
            })
            .collect();
        for (source, unconditional, conditional) in sources {
            let controller = self.state.objects[source as usize].controller;
            let conditional = if self.controls_planeswalker(controller) {
                0
            } else {
                conditional
            };
            for (amount, kind) in [
                (unconditional, StackKind::CopyEndStepSacrifice),
                (conditional, StackKind::CopyEndStepConditionalSacrifice),
            ] {
                for _ in 0..amount {
                    let mut item = self.activation_item(controller, source, 0);
                    item.kind = kind;
                    item.additional_triggers = trigger_multiplicity::additional_triggers(
                        &self.characteristic_query(),
                        source,
                    );
                    self.state.pending_triggers.push(item);
                }
            }
        }
    }
    pub(super) fn sacrifice_exact_source(&mut self, item: &SpellView) {
        if let Some(source) = self.exact_controlled_sacrifice_source(item) {
            self.sacrifice_batch(&[(item.controller, source.id)]);
        }
    }
    fn exact_controlled_sacrifice_source(&self, item: &SpellView) -> Option<StackSourceView> {
        item.source.filter(|source| {
            self.on_battlefield(source.id)
                && self.object_ref(source.id) == source.object
                && self.state.objects[source.id as usize].controller == item.controller
        })
    }
    pub(super) fn exact_source_can_sacrifice(&self, item: &SpellView) -> bool {
        self.exact_controlled_sacrifice_source(item)
            .is_some_and(|source| {
                !ability_world::CharacteristicWorld::sacrifice_prohibited(self, source.id)
            })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct NightmareCull {
    candidates: legality_work::Rows<ObjectRef>,
    protected: legality_work::Rows<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn cull_bytes(cull: &Option<Box<NightmareCull>>) -> usize {
    cull.as_ref().map_or(0, |c| {
        std::mem::size_of::<NightmareCull>()
            + (c.candidates.len() + c.protected.len()) * std::mem::size_of::<ObjectRef>()
    })
}
fn update_graveyard_arrivals(
    history: &mut Option<SharedVec<ObjectRef>>,
    after: ObjectRef,
    card_arrival: bool,
) {
    if let Some(rows) = history
        && let Ok(at) = rows.binary_search_by_key(&after.card, |r| r.card)
    {
        rows.remove(at);
    }
    if card_arrival {
        let rows = history.get_or_insert_with(Default::default);
        let at = rows.partition_point(|r| r.card < after.card);
        rows.insert(at, after);
    } else if history.as_ref().is_some_and(|rows| rows.is_empty()) {
        *history = None;
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn graveyard_entry_this_turn(&self, object: ObjectRef) -> bool {
        ability_evaluation::entered_graveyard(self, object)
    }
    /// Called only after a real successful transition, with its final destination.
    pub(super) fn copy_characteristic_zone_commit(
        &mut self,
        before: &ObjectView,
        after: ObjectRef,
        destination: Zone,
    ) {
        self.forget_mayhem_discard(before.reference);
        // Only the resulting exact graveyard incarnation qualifies. A previous
        // Food may have been a noncreature on the battlefield, so record cards,
        // not just creature deaths; resolution checks current graveyard types.
        if let Some(rows) = &mut self.state.battlefield_graveyard_entries
            && let Ok(at) = rows.binary_search_by_key(&before.id, |r| r.card)
        {
            rows.remove(at);
        }
        if destination == Zone::Graveyard
            && before.zone == Zone::Battlefield
            && !before.is_token()
            && !before.card.is_emblem()
        {
            let rows = self
                .state
                .battlefield_graveyard_entries
                .get_or_insert_default();
            let at = rows.partition_point(|r| r.card < after.card);
            rows.insert(at, after);
        }
        if self
            .state
            .battlefield_graveyard_entries
            .as_ref()
            .is_some_and(|r| r.is_empty())
        {
            self.state.battlefield_graveyard_entries = None;
        }
        let card_arrival =
            destination == Zone::Graveyard && self.state.objects[before.id as usize].is_card();
        update_graveyard_arrivals(&mut self.state.graveyard_entries, after, card_arrival);
        if self.state.step.is_combat() {
            update_graveyard_arrivals(
                &mut self.state.combat_graveyard_entries,
                after,
                card_arrival,
            );
        }
        if let Some(cull) = &mut self.state.nightmare_cull
            && let Some(at) = cull.candidates.iter().position(|r| *r == before.reference)
        {
            cull.candidates.swap_remove(at);
            if destination == Zone::Battlefield {
                cull.protected.push(after);
            }
        }
    }
    pub(super) fn track_nightmare_copy_entries(&mut self, moves: &[entries::EntryMove]) {
        if let Some(cull) = &mut self.state.nightmare_cull {
            cull.candidates
                .extend(moves.iter().map(|m| m.before.reference));
        }
    }
    pub(super) fn exile_and_copy_graveyard_card(
        &mut self,
        item: &SpellView,
        exceptions: CopyExceptions,
        remember_entrants: bool,
    ) {
        if remember_entrants {
            self.state.active_resolution_mut().remembered_objects = None;
        }
        let Some(id) = item.targets.iter().find_map(|b| match b.target {
            Target::Card(id) => Some(id),
            _ => None,
        }) else {
            return;
        };
        // Capture printed graveyard values before the attempted move. Failure or
        // replacement of that move does not cancel the following copy instruction.
        let recipe =
            CopyRecipe::new(self.state.objects[id as usize].card).with_exceptions(exceptions);
        self.move_object(id, Zone::Exile);
        if exceptions.nightmare {
            self.state.nightmare_cull = Some(Default::default());
        }
        let completion = if remember_entrants {
            replacements::TokenCompletion::RememberEntrants
        } else {
            replacements::TokenCompletion::None
        };
        self.stage_copy_creation_inner(item.controller, recipe, 1, completion);
    }
    pub(super) fn exile_and_copy_creature_as(
        &mut self,
        item: &SpellView,
        base: (i16, i16),
        color: crate::cards::ChoiceColor,
        subtype: &'static str,
    ) {
        let Some(id) = item.targets.iter().find_map(|bound| {
            let Target::Card(id) = bound.target else {
                return None;
            };
            let object = self.state.objects.get(id as usize)?;
            (self.same_target_object(*bound)
                && object.zone == Zone::Graveyard
                && object.is_card()
                && object.card.is_creature())
            .then_some(id)
        }) else {
            return;
        };
        let definition = self.state.objects[id as usize].card;
        let event = self.move_object(id, Zone::Exile);
        if !event.moved || event.destination != Zone::Exile || self.object_ref(id) != event.after {
            return;
        }
        let mut recipe = CopyRecipe::new(definition).with_exceptions(CopyExceptions {
            base: Some(base),
            ..CopyExceptions::NONE
        });
        recipe.overrides = Some(CopyOverrides {
            kinds: Some(1),
            types: Some(CopyTypes {
                replace: true,
                ..CopyTypes::default()
            }),
            ..CopyOverrides::NONE
        });
        recipe.color_override = Some(1 << color.index());
        recipe.replacement_subtype = Some(
            crate::cards::CreatureType::from_name(subtype)
                .or_rollback("valid copy creature subtype"),
        );
        self.stage_copy_creation(item.controller, recipe, 1);
    }
    pub(super) fn exile_target_remember_spirit_copy(&mut self, item: &SpellView) {
        self.state.active_resolution_mut().remembered_copy_recipes = None;
        let Some(object) = item.targets.iter().find_map(|bound| {
            let Target::Card(id) = bound.target else {
                return None;
            };
            (self.same_target_object(*bound) && self.on_battlefield(id))
                .then(|| self.object_ref(id))
        }) else {
            return;
        };
        // The Aura clause checks the live permanent rather than its printed card in exile.
        let was_aura = ability_world::CharacteristicWorld::is_aura(self, object.card);
        let recipe = self.copiable_recipe(object);
        // A noncopying effect can mask an Aura on the battlefield. Its copy
        // would still be an Aura creature and cannot enter attached (CR303.4g).
        let copiable_aura = recipe.kinds() & 32 != 0
            && !recipe.copy_types().replace
            && recipe.top().has_subtype("Aura");
        if !was_aura && !copiable_aura && recipe.can_create_token() {
            let mut recipe = recipe.with_exceptions(CopyExceptions {
                add_card_types: 1,
                add_spirit_subtype: true,
                add_keywords: Keywords::FLYING,
                base: Some((1, 1)),
                ..CopyExceptions::NONE
            });
            recipe.color_override = Some(1);
            recipe.exceptions.add_colors = 0;
            // Exile can suspend for a linked permanent's entry. Keep the copiable
            // values in the resolution so creation begins after that entry completes.
            self.state.active_resolution_mut().remembered_copy_recipes = Some(vec![recipe].into());
        }
        self.move_object(object.card, Zone::Exile);
    }

    pub(super) fn copy_creature_from_death_event(
        &mut self,
        item: &SpellView,
        exceptions: CopyExceptions,
    ) {
        if let Some(event) = &item.event_object
            && let EventObjectFacts::DeathCopy(facts) = &event.facts
        {
            let recipe = facts.recipe.with_exceptions(exceptions);
            if recipe.can_create_token() {
                let completion = facts
                    .entry_counters
                    .map_or(replacements::TokenCompletion::None, |(kind, amount)| {
                        replacements::TokenCompletion::EntryCounters { kind, amount }
                    });
                self.stage_copy_creation_inner(item.controller, recipe, 1, completion);
            }
        }
    }

    pub(super) fn can_exile_death_copy_cards(&self, item: &SpellView) -> bool {
        item.event_object.as_ref().is_some_and(|event| {
            matches!(event.facts, EventObjectFacts::DeathCopy(_))
                && event.graveyard_objects().all(|object| {
                    self.object_ref(object.card) == object
                        && self.state.objects[object.card as usize].zone == Zone::Graveyard
                        && self.state.objects[object.card as usize].is_card()
                        && !ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                            self,
                            object.card,
                        )
                })
        })
    }

    pub(super) fn exile_death_and_copy_with_linked_trigger(
        &mut self,
        item: &SpellView,
        exceptions: CopyExceptions,
        ability: u16,
    ) {
        if !self.can_exile_death_copy_cards(item) {
            return;
        }
        let event = item.event_object.as_ref().or_rollback("event object");
        let EventObjectFacts::DeathCopy(facts) = &event.facts else {
            unreachable!("validated death recipe");
        };
        let recipe = facts.recipe.with_exceptions(exceptions);
        let moves = event
            .graveyard_objects()
            .map(|object| (object, Zone::Exile))
            .collect::<Vec<_>>();
        let Some(events) = self
            .plan_atomic_zone_cost(&moves)
            .and_then(|plans| self.commit_atomic_zone_cost(plans))
        else {
            return;
        };
        let exiled = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Exile)
            .flat_map(ZoneChange::objects_after)
            .collect::<Box<[_]>>();
        self.finish_zone_events(&events, &[]);
        if exiled.is_empty() || !recipe.can_create_token() {
            return;
        }
        let template = CopiedTriggerTemplate {
            definition: item.trigger_definition(),
            ability,
            kind: CopiedTriggerKind::Program,
            cohort: self.next_role_timestamp(),
        };
        let recipe = self.recipe_with_triggers(recipe, [template]);
        self.stage_copy_creation_inner(
            item.controller,
            recipe,
            1,
            replacements::TokenCompletion::LinkExilesToCopiedTrigger {
                group: recipe
                    .copied_trigger_group
                    .or_rollback("added trigger group"),
                exiled,
            },
        );
    }

    pub(super) fn pay_life_exile_death_and_copy(
        &mut self,
        item: &SpellView,
        life: i128,
        exceptions: CopyExceptions,
    ) {
        if !self.can_exile_death_copy_cards(item) {
            return;
        }
        let event = item.event_object.as_ref().or_rollback("event object");
        let EventObjectFacts::DeathCopy(facts) = &event.facts else {
            unreachable!("death copy cost has a frozen recipe");
        };
        let recipe = facts.recipe;
        let moves = event
            .graveyard_objects()
            .map(|object| (object, Zone::Exile))
            .collect::<Vec<_>>();
        let Some(plans) = self.plan_atomic_zone_cost(&moves) else {
            return;
        };
        self.pay_life(item.controller, life);
        let events = self
            .commit_atomic_zone_cost(plans)
            .or_rollback("frozen exact exile cost");
        self.finish_zone_events(&events, &[]);
        if recipe.can_create_token() {
            self.stage_copy_creation(item.controller, recipe.with_exceptions(exceptions), 1);
        }
    }
    pub(super) fn exile_other_nightmares(&mut self, player: Player) {
        let Some(cull) = self.state.nightmare_cull.take() else {
            return;
        };
        let ids: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, o)| {
                let id = id as CardId;
                (o.zone == Zone::Battlefield
                    && o.controller == player
                    && o.is_token()
                    && self.has_subtype(id, "Nightmare")
                    && !cull.protected.contains(&self.object_ref(id)))
                .then_some(id)
            })
            .collect();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        self.finish_zone_events(&events, &[]);
    }
}
