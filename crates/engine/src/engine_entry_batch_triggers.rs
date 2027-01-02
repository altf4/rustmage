//! Exact entry-event cohorts with last battlefield copiable values, never new incarnations.
use super::*;
use crate::cards::{ARTIFACT_KIND, CREATURE_KIND, StaticAbilityFragment};
use ability_world::CharacteristicWorld;

/// Frozen immediately after a whole entry batch. A prohibition can depend on
/// the entrant (Torpor Orb) or on the observing permanent's controller.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct EntryTriggerRules {
    entrant_kind_mask: u16,
    suppressed_controllers: [bool; 2],
    artifact_or_creature_extras: [usize; 2],
    artifact_or_creature_entrants: linear::IdSet,
    pub(super) grant_origins: copy_grant_origins::BatchOrigins,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EntryTriggerRules {
    pub(super) fn suppresses_entrant(&self, entrant: &ObjectView) -> bool {
        entrant.kinds & self.entrant_kind_mask != 0
    }

    /// A card leaving another zone to enter as a creature cannot cause an
    /// ability to trigger either. Use its characteristics after entering.
    pub(super) fn suppresses_departure(&self, game: &Game, event: &ZoneChange) -> bool {
        self.entrant_kind_mask != 0
            && event.destination == Zone::Battlefield
            && game.current_kinds(event.after.card) & self.entrant_kind_mask != 0
    }

    pub(super) fn suppresses_source(&self, source: &ObjectView) -> bool {
        source.zone == Zone::Battlefield && self.suppressed_controllers[source.controller.index()]
    }

    pub(super) fn extra_artifact_or_creature_triggers(
        &self,
        source: &ObjectView,
        entrants: &[ObjectRef],
    ) -> usize {
        let extra = self.artifact_or_creature_extras[source.controller.index()];
        if extra != 0
            && entrants.iter().any(|&object| {
                self.artifact_or_creature_entrants
                    .contains(linear::identity(Some(object)))
            })
        {
            extra
        } else {
            0
        }
    }
}

pub(super) trait EntryProhibition {
    fn has_opponent_entry_trigger_prohibition(self) -> bool;
}

impl EntryProhibition for Card {
    fn has_opponent_entry_trigger_prohibition(self) -> bool {
        self.static_fragments()
            .any(opponent_entry_trigger_prohibition)
    }
}

fn opponent_entry_trigger_prohibition(fragment: &crate::cards::StaticAbilityFragment) -> bool {
    matches!(
        fragment,
        crate::cards::StaticAbilityFragment::OpponentPermanentEntryTriggersProhibited
    )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EntryBatchCopyView {
    pub object: ObjectRef,
    pub recipe: CopyRecipe,
}
impl SpellView {
    // Copies can themselves have been copied. Walk the owned chain
    // once without using the call stack for each level.
    pub(super) fn visit_copy_chain_mut(&mut self, mut visit: impl FnMut(&mut SpellView)) {
        let mut item = self;
        loop {
            visit(item);
            let Some(event) = &mut item.copy_event else {
                break;
            };
            item = &mut event.spell;
        }
    }
    fn capture_entering_explorer_departure(&mut self, before: &[&ObjectView]) {
        self.visit_copy_chain_mut(|item| {
            if let Some(saved) = &mut item.entering_explorer
                && let Some(view) = before
                    .iter()
                    .find(|view| view.zone == Zone::Battlefield && view.reference == saved.object)
            {
                **saved = ExplorerView::from_view(view);
            }
        });
    }
    fn capture_entry_group_departure(&mut self, before: &[&ObjectView]) {
        self.visit_copy_chain_mut(|item| {
            if let Some(event) = &mut item.event_object
                && let EventObjectFacts::CopiableGroup(rows) = &mut event.facts
            {
                for row in rows {
                    if let Some(view) = before
                        .iter()
                        .find(|view| view.zone == Zone::Battlefield && view.reference == row.object)
                    {
                        row.recipe = view
                            .copy_recipe
                            .unwrap_or_else(|| CopyRecipe::new(view.card));
                    }
                }
            }
        });
    }
}

impl EventObjectView {
    fn capture_subject_characteristics(&mut self, before: &[&ObjectView]) {
        match &mut self.facts {
            EventObjectFacts::Controller(controller) => {
                if let Some(view) = before.iter().find(|view| {
                    matches!(view.zone, Zone::Battlefield | Zone::Stack)
                        && view.reference == self.object
                }) {
                    *controller = view.controller;
                    self.conniver_creature = Some(view.is_creature());
                }
            }
            EventObjectFacts::BattlefieldName(name) => {
                if let Some(view) = before
                    .iter()
                    .find(|view| view.zone == Zone::Battlefield && view.reference == self.object)
                {
                    *name = view.name();
                }
            }
            _ => {}
        }
    }
}

/// Conditions that can observe a *different* object's entry or creation.
/// Entrants retain every template. Keep this list in sync with the observer
/// arms of `zone_triggers` and the batch consumers in `finish_zone_events_caused_by`.
pub(super) fn observes_other_entry(condition: TriggerCondition) -> bool {
    matches!(
        condition.event(),
        TriggerCondition::Enters { .. }
            | TriggerCondition::FilteredEntersOrTurnsFaceUpYou { .. }
            | TriggerCondition::ControlledSubtypeEntersIfCastByController(_)
            | TriggerCondition::ControlledPermanentEntersFrom(_)
            | TriggerCondition::ControlledPermanentTransformsOrEntersTransformed
            | TriggerCondition::CreatureEntersFromYourGraveyard
            | TriggerCondition::CreatureEntersFromOrCastFromYourGraveyard
            | TriggerCondition::OwnedCommanderEntersOrAttacks
            | TriggerCondition::NontokenCreatureEntersYouWithoutSameName
            | TriggerCondition::OtherControlledCreatureEntersOrDiesIfGreaterPower
            | TriggerCondition::OtherCreatureEntersYouIfGreaterStats
            | TriggerCondition::CreatureEntersUnderEnchantedPlayer
            | TriggerCondition::SubtypeEntersYouWithOthers { .. }
            | TriggerCondition::Eerie
            | TriggerCondition::FaceDownPermanentEntersOrTurnsUpYou
            | TriggerCondition::CreatureEntersYouIfCast
            | TriggerCondition::ControlledCreatureAttacksOrEntersAttacking
            | TriggerCondition::OpponentLandEntersAfterAnother
            // These consumers share the frozen sources with per-entrant triggers.
            | TriggerCondition::YouCreateTokenWithSubtype(_)
            | TriggerCondition::ControlledAuraAttachesToOpponentNonland
            | TriggerCondition::ControlledAuraAttachesToControlledCreature
            | TriggerCondition::CreaturesFromGraveyardEnterYou { .. }
            | TriggerCondition::FilteredEntersBatchYou { .. }
            | TriggerCondition::CreaturesEnterYouWithoutManaSpent
            | TriggerCondition::TokensEnterYou
            | TriggerCondition::TokensEnterOpponent
            | TriggerCondition::NontokenCreaturesEnterFromExile
            | TriggerCondition::PermanentEntryCausedAbilityToTrigger
    )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Merge persistent observers with the entrants' own triggers. An
    /// entrant may also observe another entrant. Freeze it exactly once,
    /// in arena order, before any of the per-event triggers are queued.
    pub(super) fn entry_trigger_sources(&self, events: &[ZoneChange]) -> Vec<ObjectView> {
        if !events
            .iter()
            .any(|e| e.token_created || e.moved && e.destination == Zone::Battlefield)
        {
            return Vec::new();
        }
        let mut sources = Vec::new();
        // A donor or copied template can change without a zone transition.
        // Recheck these uncommon boards against the live trigger definitions.
        if self.state.copied_trigger_groups.is_some() || self.state.borrowed_links.is_some() {
            for (i, object) in self.state.objects.iter().enumerate() {
                let id = i as CardId;
                if (object.zone == Zone::Battlefield
                    || object.zone == Zone::Command && object.card.is_emblem())
                    && self.has_trigger(id, |a| observes_other_entry(a.condition))
                {
                    sources.push(id);
                }
            }
        }
        for &id in self.state.entry_observers.as_slice() {
            let object = &self.state.objects[id as usize];
            if matches!(object.zone, Zone::Battlefield | Zone::Graveyard)
                || object.zone == Zone::Command && object.card.is_emblem()
            {
                sources.push(id);
            }
        }
        for event in events {
            if event.moved && event.destination == Zone::Battlefield {
                let id = event.after.card;
                if self.on_battlefield(id) && self.has_trigger(id, |_| true) {
                    sources.push(id);
                }
            }
        }
        linear::order(&mut sources, |&id| u128::from(id));
        sources.dedup();
        let mut ids = sources.into_iter();
        let Some(first) = ids.next() else {
            return Vec::new();
        };
        let Some(second) = ids.next() else {
            return vec![self.object_view(first)];
        };
        ability_evaluation::during_visit(self, || {
            let query = self.characteristic_query().with_contributor_index();
            [first, second]
                .into_iter()
                .chain(ids)
                .map(|id| query.object_view(id))
                .collect()
        })
    }

    pub(super) fn entry_trigger_rules(&self, events: &[ZoneChange]) -> EntryTriggerRules {
        ability_evaluation::during_visit(self, || self.freeze_entry_trigger_rules(events))
    }

    fn freeze_entry_trigger_rules(&self, events: &[ZoneChange]) -> EntryTriggerRules {
        let mut rules = EntryTriggerRules::default();
        for &id in &self.state.static_sources {
            let source = &self.state.objects[id as usize];
            if source.zone != Zone::Battlefield {
                continue;
            }
            let mask = source.card.entry_trigger_suppression();
            if mask != 0 && self.printed_abilities_available(id) {
                rules.entrant_kind_mask |= mask;
            }
            let adds_entry_trigger = |fragment: &StaticAbilityFragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::AdditionalArtifactOrCreatureEntryTriggers
                )
            };
            if !events.is_empty()
                && source.card.static_fragments().any(adds_entry_trigger)
                && self.continuous_fragment_available(id, adds_entry_trigger)
            {
                rules.artifact_or_creature_extras[source.controller.index()] += 1;
            }
        }
        for &id in trigger_multiplicity::TriggerMultiplicityState::providers(self) {
            let source = &self.state.objects[id as usize];
            if source.zone == Zone::Battlefield
                && source.card.has_opponent_entry_trigger_prohibition()
                && self.continuous_fragment_available(id, opponent_entry_trigger_prohibition)
            {
                rules.suppressed_controllers[source.controller.other().index()] = true;
            }
        }
        if rules.artifact_or_creature_extras != [0; 2] {
            let query = self.characteristic_query();
            for event in events {
                if event.moved
                    && event.destination == Zone::Battlefield
                    && self.on_battlefield(event.after.card)
                    && self.object_ref(event.after.card) == event.after
                    && query.kinds(event.after.card) & (ARTIFACT_KIND | CREATURE_KIND) != 0
                {
                    rules
                        .artifact_or_creature_entrants
                        .insert(linear::identity(Some(event.after)));
                }
            }
        }
        rules
    }

    pub(super) fn entry_batch_copy_options(&self) -> Vec<EntryBatchCopyView> {
        let Some(event) = self
            .state
            .resolving
            .as_ref()
            .and_then(|r| r.item.event_object.as_ref())
        else {
            return Vec::new();
        };
        let EventObjectFacts::CopiableGroup(rows) = &event.facts else {
            return Vec::new();
        };
        rows.iter()
            .map(|row| {
                if self
                    .state
                    .objects
                    .get(row.object.card as usize)
                    .is_some_and(|object| {
                        object.zone == Zone::Battlefield
                            && object.generation == row.object.generation
                    })
                {
                    EntryBatchCopyView {
                        object: row.object,
                        recipe: self.copiable_recipe(row.object),
                    }
                } else {
                    *row
                }
            })
            .collect()
    }
    pub(super) fn choose_entry_batch_copy(&mut self, object: ObjectRef) {
        let recipe = self
            .entry_batch_copy_options()
            .iter()
            .find(|row| row.object == object)
            .or_rollback("choose entry batch copy")
            .recipe;
        let controller = self.state.active_resolution().item.controller;
        self.stage_copy_creation(controller, recipe, 1);
        self.run_program();
    }
    pub(super) fn capture_owned_event_object_departures<'a>(
        &mut self,
        before: &[&ObjectView],
        departing_view: impl Fn(ObjectRef) -> Option<&'a ObjectView>,
    ) {
        let mut equipment_subjects = Vec::new();
        let mut blocked_subjects = Vec::new();
        let mut attack_subjects = Vec::new();
        self.visit_owned_entry_packets(|item| {
            item.capture_entering_explorer_departure(before);
            item.capture_entry_group_departure(before);
            item.capture_chosen_cost_creature_departure(before);
            item.visit_with_captured_copies_mut(|packet| {
                let Some(event) = &mut packet.event_object else {
                    return;
                };
                if event.subtype_lki.is_some()
                    && let Some(view) = before
                        .iter()
                        .find(|view| view.zone == Zone::Exile && view.reference == event.object)
                {
                    event.subtype_lki = Some(DamageFacts::from_view(view));
                }
                if matches!(event.facts, EventObjectFacts::AttachedEquipment(_))
                    && before.iter().any(|view| {
                        view.zone == Zone::Battlefield && view.reference == event.object
                    })
                {
                    equipment_subjects.push(event.object);
                }
                if matches!(event.facts, EventObjectFacts::BlockersAtSourceDeparture(_))
                    && before.iter().any(|view| {
                        view.zone == Zone::Battlefield && view.reference == event.object
                    })
                {
                    blocked_subjects.push(event.object);
                }
                if let EventObjectFacts::DamageDealtWithController { controller, .. } =
                    &mut event.facts
                    && let Some(last) = departing_view(event.object)
                {
                    *controller = last.controller;
                }
                if let EventObjectFacts::PlusOneCounters(count) = &mut event.facts
                    && let Some(last) = departing_view(event.object)
                {
                    *count = last.counters.plus_one;
                }
                event.capture_subject_characteristics(before);
                if let EventObjectFacts::DefenderAttackDepartures(saved) = &mut event.facts {
                    for (_, defender, controller) in saved {
                        if let CombatDefender::Planeswalker(object) = *defender
                            && let Some(view) = before.iter().find(|view| {
                                view.zone == Zone::Battlefield && view.reference == object
                            })
                        {
                            *controller = (view.kinds & crate::cards::PLANESWALKER_KIND != 0)
                                .then_some(view.controller);
                        }
                    }
                    attack_subjects.extend(
                        before
                            .iter()
                            .filter(|view| {
                                view.zone == Zone::Battlefield
                                    && event.refers_to_object(view.reference)
                            })
                            .map(|view| view.reference),
                    );
                }
            });
        });
        if !attack_subjects.is_empty() {
            self.capture_departing_attack_defenders(attack_subjects);
        }
        if equipment_subjects.is_empty() && blocked_subjects.is_empty() {
            return;
        }
        let mut blockers: std::collections::BTreeMap<_, Vec<_>> = blocked_subjects
            .into_iter()
            .map(|subject| (subject, Vec::new()))
            .collect();
        if !blockers.is_empty() {
            for &(blocker, attacker) in &self.state.blocks {
                if let Some(row) = blockers.get_mut(&self.object_ref(attacker))
                    && self.on_battlefield(blocker)
                    && self.is_creature(blocker)
                {
                    row.push(self.object_ref(blocker));
                }
            }
        }
        let mut equipment: std::collections::BTreeMap<_, Vec<_>> = equipment_subjects
            .into_iter()
            .map(|subject| (subject, Vec::new()))
            .collect();
        if !equipment.is_empty() {
            for (recipient, attachment) in self.live_equipment_links() {
                if let Some(row) = equipment.get_mut(&recipient) {
                    row.push(attachment);
                }
            }
            for row in equipment.values_mut() {
                row.sort_unstable();
            }
        }
        self.visit_owned_entry_packets(|item| {
            item.visit_with_captured_copies_mut(|packet| {
                let Some(event) = &mut packet.event_object else {
                    return;
                };
                match &mut event.facts {
                    EventObjectFacts::AttachedEquipment(saved) => {
                        if let Some(current) = equipment.get(&event.object) {
                            saved.clone_from(current);
                        }
                    }
                    EventObjectFacts::BlockersAtSourceDeparture(saved) => {
                        if let Some(current) = blockers.get(&event.object) {
                            saved.clone_from(current);
                        }
                    }
                    _ => (),
                }
            });
        });
    }

    fn capture_departing_attack_defenders(&mut self, mut subjects: Vec<ObjectRef>) {
        subjects.sort_unstable();
        subjects.dedup();
        let defenders: Vec<_> = subjects
            .into_iter()
            .map(|object| {
                let defender = self
                    .state
                    .attackers
                    .iter()
                    .find(|attack| attack.card == object.card)
                    .and_then(|attack| {
                        let defender = attack.defender?;
                        let controller = self.player_or_planeswalker_defender(defender)?;
                        self.attack_threatens_player_or_planeswalker(attack, controller)
                            .then_some((defender, controller))
                    });
                (object, defender)
            })
            .collect();
        self.visit_owned_entry_packets(|item| {
            item.visit_with_captured_copies_mut(|packet| {
                let Some(event) = &mut packet.event_object else {
                    return;
                };
                for &(object, defender) in &defenders {
                    if event.refers_to_object(object)
                        && let EventObjectFacts::DefenderAttackDepartures(saved) = &mut event.facts
                    {
                        // The plan can still be prevented. A later attempt must
                        // replace this sample, even if combat membership changed.
                        saved.retain(|&(previous, _, _)| previous != object);
                        saved.extend(defender.map(|(defender, player)| {
                            let controller = matches!(defender, CombatDefender::Planeswalker(_))
                                .then_some(player);
                            (object, defender, controller)
                        }));
                    }
                }
            });
        });
    }
    /// Phasing makes a permanent absent without a zone change. Capture the
    /// characteristics read by waiting explore, connive, endure, and cost effects.
    pub(super) fn capture_phased_object_facts(&mut self, before: &[&ObjectView]) {
        self.visit_owned_entry_packets(|item| {
            item.capture_entering_explorer_departure(before);
            item.capture_chosen_cost_creature_departure(before);
            item.visit_with_captured_copies_mut(|packet| {
                if let Some(event) = &mut packet.event_object {
                    event.capture_subject_characteristics(before);
                }
            });
        });
    }
    fn visit_owned_entry_packets(&mut self, mut capture: impl FnMut(&mut SpellView)) {
        self.state.stack.iter_mut().for_each(&mut capture);
        self.state
            .pending_triggers
            .iter_mut()
            .for_each(&mut capture);
        self.state
            .ordering_triggers
            .iter_mut()
            .for_each(&mut capture);
        if let Some(row) = &mut self.state.announcing {
            capture(&mut row.item);
        }
        if let Some(row) = &mut self.state.resolving {
            capture(&mut row.item);
        }
        if let Some(row) = &mut self.state.activation_payment {
            capture(&mut row.item);
        }
        if let Some(rows) = &mut self.state.mana_announcement_stack {
            for row in rows.iter_mut() {
                capture(&mut row.announcement.item);
            }
        }
        if let Some(copy) = &mut self.state.stack_copy_data {
            copy.visit_owned_packets(&mut capture);
        }
        if let Some(rows) = &mut self.state.replacements {
            rows.visit_owned_packets(&mut capture);
        }
        if let Some(rows) = self
            .state
            .entry_batch
            .as_mut()
            .and_then(|batch| batch.replacement_resume.as_deref_mut())
        {
            rows.visit_owned_packets(&mut capture);
        }
        if let Some(rows) = &mut self.state.delayed_returns {
            for row in rows.iter_mut() {
                capture(&mut row.item);
            }
        }
        if let Some(rows) = &mut self.state.linked_choices {
            for row in &mut rows.delayed_steps {
                if row.tracks_departing_equipment() {
                    capture(&mut row.item);
                }
            }
        }
    }
    fn queue_entry_batch_without_spent_mana(
        &mut self,
        source: &ObjectView,
        index: usize,
        events: &[ZoneChange],
        rules: &EntryTriggerRules,
    ) {
        let mut entrants = Vec::new();
        for event in events {
            if !event.moved
                || event.destination != Zone::Battlefield
                || !self.on_battlefield(event.after.card)
                || self.object_ref(event.after.card) != event.after
            {
                continue;
            }
            let entrant = self.object_view(event.after.card);
            if entrant.controller != source.controller
                || rules.suppresses_entrant(&entrant)
                || (entrant.reference != source.reference
                    && (!entrant.is_creature() || entrant.is_token()))
            {
                continue;
            }
            if event
                .cast_event
                .as_ref()
                .is_some_and(|cast| cast.payment != [0; 6])
            {
                return;
            }
            entrants.push(entrant.reference);
        }
        if !entrants.is_empty() && self.queue_trigger(source, index) {
            self.add_entry_trigger_multiplicity(source, &entrants, rules);
            self.state.pending_trigger_mut().refer_objects(entrants);
        }
    }

    pub(super) fn queue_entry_copy_trigger(
        &mut self,
        source: &ObjectView,
        index: usize,
        entrants: &[ObjectRef],
        rules: &EntryTriggerRules,
    ) {
        if entrants.is_empty() || !self.queue_trigger(source, index) {
            return;
        }
        self.add_entry_trigger_multiplicity(source, entrants, rules);
        let rows = entrants
            .iter()
            .copied()
            .map(|object| EntryBatchCopyView {
                object,
                recipe: self.copiable_recipe(object),
            })
            .collect();
        let packet = self.state.pending_trigger_mut();
        packet.set_event_object(EventObjectView {
            object: entrants[0],
            facts: EventObjectFacts::CopiableGroup(rows),
            semantic_objects: None,
            conniver_creature: None,
            subtype_lki: None,
        });
        packet.refer_objects(entrants.iter().copied());
    }

    pub(super) fn no_other_creature_shares_entrant_name(
        &self,
        player: Player,
        entrant: ObjectRef,
        name: &str,
    ) -> bool {
        use crate::card_names::same_name;
        name.is_empty()
            || !self.state.objects.iter().enumerate().any(|(id, object)| {
                let id = id as CardId;
                match object.zone {
                    Zone::Battlefield => {
                        object.controller == player
                            && self.object_ref(id) != entrant
                            && same_name(name, self.object_name(id))
                            && self.is_creature(id)
                    }
                    Zone::Graveyard => {
                        object.owner == player
                            && object.is_card()
                            && object.card.is_creature()
                            && same_name(name, self.object_name(id))
                    }
                    _ => false,
                }
            })
    }

    pub(super) fn entry_predicate_matches(
        &self,
        mut predicate: crate::cards::EntryPredicate,
        source: &ObjectView,
        entered: &ObjectView,
    ) -> bool {
        use crate::cards::EntryPredicate;
        let same = entered.reference == source.reference;
        while let EntryPredicate::SourceOr(other) = predicate {
            if same {
                return true;
            }
            predicate = *other;
        }
        match predicate {
            EntryPredicate::SourceOr(_) => unreachable!(),
            EntryPredicate::Permanent {
                kinds,
                subtypes,
                tokens,
            } => {
                (kinds == 0 || entered.kinds & kinds != 0)
                    && tokens.is_none_or(|tokens| entered.is_token() == tokens)
                    && (subtypes.is_empty()
                        || subtypes.iter().any(|subtype| {
                            entered.has_subtype(source.text_changes.subtype(subtype))
                        }))
            }
            EntryPredicate::CreatureNamed(name) => {
                entered.is_creature() && crate::card_names::same_name(entered.name(), name)
            }
            EntryPredicate::CreatureWithColor(color) => {
                entered.is_creature()
                    && entered.colors & (1 << source.text_changes.color(color).index()) != 0
            }
            EntryPredicate::ColorlessCreature => entered.is_creature() && entered.colors == 0,
            EntryPredicate::CreatureWithKeyword(keyword) => {
                entered.is_creature()
                    && entered
                        .keywords
                        .contains(source.text_changes.keywords(keyword))
            }
            EntryPredicate::CreatureWithCounter(kind) => {
                entered.is_creature() && entered.counters.get(kind) != 0
            }
            EntryPredicate::CreaturePowerEqualsToughness => {
                entered.is_creature() && entered.power == entered.toughness
            }
            EntryPredicate::NonbasicLand => entered.kinds & 2 != 0 && !entered.card.is_basic_land(),
            EntryPredicate::CreatureToughnessGreaterThanPower => {
                entered.is_creature() && entered.toughness > entered.power
            }
            EntryPredicate::SourceChosenCreatureType => {
                matches!(source.entry_choice, Some(EntryChoiceValue::CreatureType(typ)) if entered.has_subtype(typ.name()))
            }
            EntryPredicate::FaceDown => self.is_face_down(entered.reference),
            EntryPredicate::FaceDownCreature => {
                entered.is_creature() && self.is_face_down(entered.reference)
            }
            EntryPredicate::Snow => entered.snow,
            EntryPredicate::LegendaryCreature => entered.is_creature() && entered.is_legendary(),
            EntryPredicate::LegendarySubtype(subtype) => {
                entered.is_legendary() && entered.has_subtype(subtype)
            }
            EntryPredicate::ArtifactManaValueAtLeast(minimum) => {
                entered.kinds & 16 != 0 && self.object_mana_value(entered.id) >= u64::from(minimum)
            }
            EntryPredicate::CreatureManaValueAtMost(maximum) => {
                entered.is_creature() && self.object_mana_value(entered.id) <= u64::from(maximum)
            }
            EntryPredicate::CreatureManaValueAtLeast(minimum) => {
                entered.is_creature() && self.object_mana_value(entered.id) >= u64::from(minimum)
            }
            EntryPredicate::CreatureWithoutSubtype(subtype) => {
                entered.is_creature() && !entered.has_subtype(subtype)
            }
            EntryPredicate::CreaturePowerAtLeast(minimum) => {
                entered.is_creature() && entered.power >= i128::from(minimum)
            }
            EntryPredicate::CreaturePowerAtMost(maximum) => {
                entered.is_creature() && entered.power <= i128::from(maximum)
            }
            EntryPredicate::KindOrSubtype { kinds, subtype } => {
                entered.kinds & kinds != 0
                    || entered.has_subtype(source.text_changes.subtype(subtype))
            }
            EntryPredicate::NoncreatureNonland => entered.kinds & (1 | 2) == 0,
        }
    }

    /// Capture genuine entry-trigger occurrences at the event, before later
    /// instructions or state-based actions can remove an observing permanent.
    pub(super) fn observe_entry_triggers(&mut self, first: usize, sources: &[ObjectView]) {
        let end = self.state.pending_triggers.len();
        if first == end {
            return;
        }
        let observers: Vec<_> = sources
            .iter()
            .filter(|source| source.zone == Zone::Battlefield)
            .flat_map(|source| {
                source
                    .trigger_templates()
                    .filter_map(move |(index, ability)| {
                        (ability.condition.event()
                            == TriggerCondition::PermanentEntryCausedAbilityToTrigger)
                            .then_some((source, index))
                    })
            })
            .collect();
        if observers.is_empty() {
            return;
        }
        let mut causes = Vec::new();
        for index in first..end {
            let packet = &mut self.state.pending_triggers[index];
            let controller = packet.controller;
            causes.push(StackLink {
                id: packet.id,
                controller,
            });
            let extra = std::mem::take(&mut packet.additional_triggers);
            if extra > 0 {
                let template = packet.clone();
                for _ in 0..extra {
                    let mut occurrence = template.clone();
                    occurrence.id = self.next_stack_id();
                    causes.push(StackLink {
                        id: occurrence.id,
                        controller,
                    });
                    self.state.pending_triggers.push(occurrence);
                }
            }
        }
        for cause in causes {
            for &(source, index) in &observers {
                if self.queue_trigger(source, index) {
                    self.state.pending_trigger_mut().related_stack = Some(cause);
                }
            }
        }
    }

    pub(super) fn batch_entry_triggers(
        &mut self,
        events: &[ZoneChange],
        sources: &[ObjectView],
        rules: &EntryTriggerRules,
    ) {
        for source in sources {
            if rules.suppresses_source(source) {
                continue;
            }
            for (index, ability) in source.trigger_templates() {
                let (other, predicate) = match ability.condition.event() {
                    TriggerCondition::CreaturesFromGraveyardEnterYou { other } => (other, None),
                    TriggerCondition::FilteredEntersBatchYou { predicate, other }
                        if source.zone == Zone::Battlefield =>
                    {
                        (other, Some(predicate))
                    }
                    TriggerCondition::CreaturesEnterYouWithoutManaSpent
                        if source.zone == Zone::Battlefield =>
                    {
                        self.queue_entry_batch_without_spent_mana(source, index, events, rules);
                        continue;
                    }
                    _ => continue,
                };
                let entrants: Vec<_> = events
                    .iter()
                    .filter_map(|event| {
                        if !event.moved
                            || event.destination != Zone::Battlefield
                            || (predicate.is_none()
                                && event.before.zone != Zone::Graveyard
                                && event.cast_origin != Some(Zone::Graveyard))
                            || (other && event.after == source.reference)
                            || !self.on_battlefield(event.after.card)
                            || self.object_ref(event.after.card) != event.after
                        {
                            return None;
                        }
                        let entered = self.object_view(event.after.card);
                        (entered.controller == source.controller
                            && !rules.suppresses_entrant(&entered)
                            && predicate.map_or_else(
                                || entered.is_creature(),
                                |predicate| {
                                    self.entry_predicate_matches(predicate, source, &entered)
                                },
                            ))
                        .then_some(event.after)
                    })
                    .collect();
                if predicate.is_none() {
                    self.queue_entry_copy_trigger(source, index, &entrants, rules);
                } else if !entrants.is_empty() && self.queue_trigger(source, index) {
                    self.add_entry_trigger_multiplicity(source, &entrants, rules);
                    self.state.pending_trigger_mut().refer_objects(entrants);
                }
            }
        }
    }
}
