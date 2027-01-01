//! Exact linked exile incarnations and choice continuations.
use super::*;
use crate::cards::StaticAbilityFragment;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LinkedExileMode {
    ReturnCreature {
        plus_one: u64,
        link: Option<u16>,
    },
    AssimilateCreature,
    CopyMutant,
    CopyCreatureUntilEndOfTurn,
    CopyCreatureAtManaValue(u64),
    ReturnCreatureAtManaValue {
        value: u64,
        types: &'static [&'static str],
    },
    CopyWhileAttached,
    BorrowCreatureAbilities,
}

fn mutant_copy(card: Card) -> CopyRecipe {
    let mut recipe = CopyRecipe::new(card);
    recipe.overrides = Some(CopyOverrides {
        legendary: Some(false),
        types: Some(CopyTypes {
            mutant: true,
            ..CopyTypes::default()
        }),
        ..CopyOverrides::NONE
    });
    recipe
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn linked_exile_for_item(&self, item: &SpellView) -> Vec<ObjectRef> {
        let Some(source) = item.source else {
            return Vec::new();
        };
        self.linked_exile_for_cohort(
            source.object,
            item.source_ability_origin,
            item.linked_activation_cohort(),
        )
    }

    pub(super) fn start_linked_exile_owner_casts(&mut self, item: &SpellView) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let mut by_owner = [Vec::new(), Vec::new()];
        for object in self.iter_linked_exile_for_cohort(
            source.object,
            item.source_ability_origin,
            item.linked_activation_cohort(),
        ) {
            if self.is_exact_face_up_exile_card(object) {
                let owner = self.state.objects[object.card as usize].owner;
                by_owner[owner.index()].push(object);
            }
        }
        // CR 607.3 and 608.2f-g: a copied first trigger can create several
        // links. Give each owner their own group of casts in APNAP order.
        let active = self.state.active;
        let first = std::mem::take(&mut by_owner[active.index()]);
        let second = std::mem::take(&mut by_owner[active.other().index()]);
        if !second.is_empty() {
            self.state.active_resolution_mut().linked_owner_casts =
                Some(Box::new((active.other(), second.into())));
        }
        if first.is_empty() {
            return self.resume_linked_exile_owner_casts();
        }
        self.offer_resolution_casts(ResolutionFreeCasts::new(active, Zone::Exile, first, None));
        true
    }

    pub(super) fn resume_linked_exile_owner_casts(&mut self) -> bool {
        let Some(next) = self.state.active_resolution_mut().linked_owner_casts.take() else {
            return false;
        };
        let (owner, remaining) = *next;
        let candidates = remaining
            .into_iter()
            .filter(|&object| self.is_exact_face_up_exile_card(object))
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return false;
        }
        self.offer_resolution_casts(ResolutionFreeCasts::new(
            owner,
            Zone::Exile,
            candidates,
            None,
        ));
        true
    }

    /// Check the intersection, not the union or pairwise overlap, of card
    /// types on exact cards still exiled with this source incarnation. Linked
    /// chapter packets retain their source after the Saga leaves the battlefield.
    pub(super) fn linked_exiles_share_card_type(&self, item: &SpellView) -> bool {
        self.linked_exile_for_item(item)
            .into_iter()
            .map(|exiled| self.current_kinds(exiled.card))
            .reduce(|common, kinds| common & kinds)
            .unwrap_or(u16::MAX)
            != 0
    }

    pub(super) fn linked_exile_distinct_mana_values_at_least(
        &self,
        item: &SpellView,
        minimum: u16,
    ) -> bool {
        if minimum == 0 {
            return true;
        }
        let Some(source) = item.source else {
            return false;
        };
        let mut distinct = std::collections::BTreeSet::new();
        self.iter_linked_exile_for_cohort(
            source.object,
            item.source_ability_origin,
            item.linked_activation_cohort(),
        )
        .filter(|object| self.state.objects[object.card as usize].is_card())
        .any(|object| {
            distinct.insert(self.object_mana_value(object.card));
            distinct.len() == usize::from(minimum)
        })
    }

    pub(super) fn link_exile_to_ability(
        &mut self,
        source: ObjectRef,
        ability_origin: Option<u64>,
        exiled: ObjectRef,
    ) {
        self.link_exile_with_cohort(source, ability_origin, None, exiled);
    }

    pub(super) fn link_exile_with_cohort(
        &mut self,
        source: ObjectRef,
        ability_origin: Option<u64>,
        acquired_link_cohort: Option<u64>,
        exiled: ObjectRef,
    ) {
        self.state
            .linked_choices
            .get_or_insert_default()
            .links
            .push(LinkedExileView {
                exiled_turn: self.state.turn,
                source,
                exiled,
                ability_origin,
                acquired_link_cohort,
            });
    }

    pub(super) fn links_before_play(&self, before: &ObjectView) -> Vec<LinkedExileView> {
        if before.zone != Zone::Exile {
            return Vec::new();
        }
        self.state
            .linked_choices
            .iter()
            .flat_map(|data| &data.links)
            .filter(|link| link.exiled == before.reference)
            .copied()
            .collect()
    }

    pub(super) fn linked_card_play_triggers(
        &mut self,
        player: Player,
        played: ObjectRef,
        links: &[LinkedExileView],
    ) {
        for (i, link) in links.iter().enumerate() {
            let source = link.source;
            if links[..i].iter().any(|earlier| earlier.source == source)
                || !self.on_battlefield(source.card)
                || self.object_ref(source.card) != source
                || self.state.objects[source.card as usize].controller != player
            {
                continue;
            }
            let view = self.object_view(source.card);
            let origin = view.temporary_copy.as_ref().map(|copy| copy.active_origin);
            for (index, ability) in view.trigger_templates() {
                if ability.condition.event() != TriggerCondition::PlayCardExiledWithSource {
                    continue;
                }
                let cohort = view.trigger_link_cohort(index);
                if links.iter().any(|candidate| {
                    candidate.source == source
                        && candidate.ability_origin == origin
                        && candidate.acquired_link_cohort == cohort
                }) && self.queue_trigger(&view, index)
                {
                    self.state.pending_trigger_mut().refer_objects([played]);
                }
            }
        }
    }

    pub(super) fn face_up_linked_cards<'a, W: ability_world::CharacteristicWorld + ?Sized>(
        &'a self,
        world: &'a W,
        source: ObjectRef,
        origin: Option<u64>,
        cohort: Option<u64>,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        self.state
            .linked_choices
            .iter()
            .flat_map(|choices| choices.links.iter())
            .filter_map(move |link| {
                let card = link.exiled;
                (link.source == source
                    && link.ability_origin == origin
                    && link.acquired_link_cohort == cohort
                    && world.reference(card.card) == card
                    && world.object(card.card).zone == Zone::Exile
                    && world.object(card.card).is_card()
                    && !self.exiled_face_down(card))
                .then_some(card)
            })
    }

    pub(super) fn linked_exile_card_types<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        source: ObjectRef,
        origin: Option<u64>,
        cohort: Option<u64>,
    ) -> u16 {
        self.face_up_linked_cards(world, source, origin, cohort)
            .fold(0, |kinds, card| kinds | world.kinds(card.card))
    }

    pub(super) fn linked_exile_colors<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        source: ObjectRef,
        origin: Option<u64>,
    ) -> u8 {
        self.face_up_linked_cards(world, source, origin, None)
            .fold(0, |colors, card| colors | (world.colors(card.card) & 31))
    }

    pub(super) fn linked_exile_keywords<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        source: ObjectRef,
        allowed: Keywords,
    ) -> (Keywords, Vec<ability_order::SourceProtection>) {
        let origin = world.ability_origin(source.card);
        let mut keywords = Keywords::NONE;
        let mut protection = Vec::new();
        for card in self.face_up_linked_cards(world, source, origin, None) {
            let mut donated = world
                .intrinsic_keywords(card.card)
                .union(world.copied_keywords(card.card));
            for fragment in world.definition(card.card).static_fragments() {
                match fragment {
                    StaticAbilityFragment::QualifiedHexproof(filter)
                        if allowed.intersects(Keywords::HEXPROOF_ABILITIES) =>
                    {
                        donated = donated.union(filter.hexproof_keyword());
                    }
                    _ if allowed.contains(Keywords::PROTECTION_ABILITIES) => {
                        if let Some(rule) = ability_order::SourceProtection::from_fragment(fragment)
                            && !legality_work::rows(&protection).contains(&rule)
                        {
                            protection.push(rule);
                        }
                    }
                    _ => {}
                }
            }
            keywords = keywords.union(donated.intersection(allowed));
        }
        (keywords, protection)
    }

    pub(super) fn remember_linked_exile_events(&mut self, item: &SpellView, events: &[ZoneChange]) {
        let Some(source) = item.source else {
            return;
        };
        for event in events {
            if event.was_card && event.moved && event.destination == Zone::Exile {
                for exiled in event.objects_after() {
                    self.link_exile_with_cohort(
                        source.object,
                        item.source_ability_origin,
                        item.linked_activation_cohort(),
                        exiled,
                    );
                }
            }
        }
    }

    pub(super) fn exile_target_library_linked(&mut self, item: &SpellView, amount: u16) {
        let ids = self
            .program_players(PlayerSet::Targeted, item)
            .flat_map(|p| exile::top_library_cards(self, p, u128::from(amount)))
            .collect::<Vec<_>>();
        self.exile_objects_linked(item, &ids);
    }

    pub(super) fn exile_objects_linked(&mut self, item: &SpellView, ids: &[CardId]) {
        self.exile_objects_linked_with_visibility(item, ids, None);
    }

    pub(super) fn exile_opposing_hand_and_graveyard_linked(&mut self, item: &SpellView) {
        let ids = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| {
                object.owner == item.controller.other()
                    && matches!(object.zone, Zone::Hand | Zone::Graveyard)
                    && object.is_card()
            })
            .map(|(id, _)| id as CardId)
            .collect::<Vec<_>>();
        self.exile_objects_linked(item, &ids);
    }

    pub(super) fn exile_objects_linked_with_visibility(
        &mut self,
        item: &SpellView,
        ids: &[CardId],
        face_down_viewers: Option<u8>,
    ) {
        let events = self.move_objects_linked_to_exile(item, ids, face_down_viewers);
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn exile_target_hand_face_down_linked(&mut self, item: &SpellView) {
        let ids: Vec<_> = self
            .program_players(PlayerSet::Targeted, item)
            .flat_map(|player| self.exact_hand(player))
            .map(|object| object.card)
            .collect();
        let events = self.move_objects_linked_to_exile(item, &ids, Some(0));
        let count = events
            .iter()
            .filter(|event| event.was_card && event.moved && event.destination == Zone::Exile)
            .flat_map(ZoneChange::objects_after)
            .count();
        self.state.active_resolution_mut().moved_count =
            Some(u64::try_from(count).capacity("exiled card count exhausted"));
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn move_objects_linked_to_exile(
        &mut self,
        item: &SpellView,
        ids: &[CardId],
        face_down_viewers: Option<u8>,
    ) -> Vec<ZoneChange> {
        let events = self.move_objects_raw(ids, Zone::Exile);
        if let Some(viewers) = face_down_viewers {
            for event in &events {
                if event.was_card && event.moved && event.destination == Zone::Exile {
                    for object in event.objects_after() {
                        self.record_linked_face_down_pile(
                            object,
                            viewers,
                            item.source.map(|source| source.object),
                        );
                    }
                }
            }
            self.group_face_down_exile_arrivals(&events);
        }
        self.remember_linked_exile_events(item, &events);
        events
    }

    pub(super) fn exile_grave_targets_linked_grant(&mut self, item: &SpellView, ability: u16) {
        let ids = self.linked_exile_target_ids(item);
        let events = self.move_objects_linked_to_exile(item, &ids, None);
        let exiled_creatures = || {
            events.iter().filter(|event| {
                event.was_card
                    && event.moved
                    && event.destination == Zone::Exile
                    && event.before.is_creature()
            })
        };
        for event in exiled_creatures() {
            self.remember_borrowed_exile(item, event.after, true);
        }
        self.finish_zone_events(&events, &[]);
        for event in exiled_creatures() {
            self.queue_reflexive(item, ability, Some(event.after));
        }
    }

    fn linked_exile_target_ids(&self, item: &SpellView) -> Vec<CardId> {
        item.targets
            .iter()
            .filter(|&&target| self.same_target_object(target))
            .filter_map(|target| target.object.map(|object| object.card))
            .collect()
    }

    pub(super) fn exile_targets_linked_remember_greatest_mana_value(&mut self, item: &SpellView) {
        let ids = self.linked_exile_target_ids(item);
        let events = self.move_objects_raw(&ids, Zone::Exile);
        let greatest = events
            .iter()
            .filter(|event| event.was_card && event.moved && event.destination == Zone::Exile)
            .flat_map(ZoneChange::objects_after)
            .map(|object| self.object_mana_value(object.card))
            .max()
            .unwrap_or(0);
        self.state.active_resolution_mut().moved_count = Some(greatest);
        self.remember_linked_exile_events(item, &events);
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn exile_targets_linked_to_ability(&mut self, item: &SpellView, link: u16) {
        if item.source.is_none() {
            return;
        }
        let ids = self.linked_exile_target_ids(item);
        let events = self.move_objects_raw(&ids, Zone::Exile);
        self.remember_ability_linked_exile_events(item, link, &events);
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn remember_ability_linked_exile_events(
        &mut self,
        item: &SpellView,
        link: u16,
        events: &[ZoneChange],
    ) {
        let Some(source) = item.source else {
            return;
        };
        let turn = self.state.turn;
        let cohort = item.linked_activation_cohort();
        let links = &mut self
            .state
            .linked_choices
            .get_or_insert_default()
            .ability_exile_links;
        for exiled in events
            .iter()
            .filter(|event| event.was_card && event.moved && event.destination == Zone::Exile)
            .flat_map(ZoneChange::objects_after)
        {
            links.push(AbilityExileLinkView {
                link,
                exile: LinkedExileView {
                    exiled_turn: turn,
                    source: source.object,
                    exiled,
                    ability_origin: item.source_ability_origin,
                    acquired_link_cohort: cohort,
                },
            });
        }
    }

    pub(super) fn ability_linked_exiles<'a>(
        &'a self,
        item: &'a SpellView,
        link: u16,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        let source = item.source.map(|source| source.object);
        let origin = item.source_ability_origin;
        let cohort = item.linked_activation_cohort();
        self.state
            .linked_choices
            .iter()
            .flat_map(|state| legality_work::rows(&state.ability_exile_links))
            .filter_map(move |row| {
                let object = row.exile.exiled;
                (row.link == link
                    && Some(row.exile.source) == source
                    && row.exile.ability_origin == origin
                    && row.exile.acquired_link_cohort == cohort
                    && self.is_exact_face_up_exile_card(object))
                .then_some(object)
            })
    }

    pub(super) fn modify_targets_by_linked_exiled_power(&mut self, item: &SpellView, link: u16) {
        let query = self.characteristic_query().with_stat_provider_index();
        let power = self
            .ability_linked_exiles(item, link)
            .map(|object| query.stats(object.card).power)
            .try_fold(0i128, i128::checked_add)
            .capacity("linked exiled power exhausted");
        if power != 0 {
            for id in self.permanent_subjects(item, Subject::Targets) {
                self.state.objects[id as usize].growth += Stats {
                    power,
                    toughness: power,
                };
            }
        }
    }

    pub(super) fn exile_targets_linked(&mut self, item: &SpellView, capture_mutant: bool) {
        let ids = self.linked_exile_target_ids(item);
        if capture_mutant && let Some(&id) = ids.first() {
            let card = self.state.objects[id as usize].card;
            self.state
                .active_resolution_mut()
                .item
                .captured_artifact_copy = Some(Box::new(mutant_copy(card)));
        }
        self.exile_objects_linked(item, &ids);
    }

    pub(super) fn resolution_linked_exile_candidates(&self, source: ObjectRef) -> Vec<ObjectRef> {
        let resolution = self.state.active_resolution();
        match self
            .state
            .linked_choices
            .as_ref()
            .and_then(|state| state.linked_exile_mode)
        {
            Some(LinkedExileMode::ReturnCreature { link, .. }) => {
                let exiles = if let Some(link) = link {
                    self.ability_linked_exiles(&resolution.item, link).collect()
                } else {
                    self.linked_exile_for_item(&resolution.item)
                };
                exiles
                    .into_iter()
                    .filter(|object| {
                        let card = &self.state.objects[object.card as usize];
                        card.is_card()
                            && card.card.is_creature()
                            && (link.is_none() || !self.exiled_face_down(*object))
                    })
                    .collect()
            }
            Some(LinkedExileMode::AssimilateCreature) => self
                .linked_exile_for_item(&resolution.item)
                .into_iter()
                .filter(|object| {
                    let card = &self.state.objects[object.card as usize];
                    card.is_card()
                        && self.current_kinds(object.card) & 1 != 0
                        && !self.exiled_face_down(*object)
                })
                .collect(),
            Some(LinkedExileMode::CopyMutant) => self.linked_exile_for_item(&resolution.item),
            Some(
                LinkedExileMode::CopyCreatureAtManaValue(value)
                | LinkedExileMode::ReturnCreatureAtManaValue { value, .. },
            ) => self
                .linked_exile_for_item(&resolution.item)
                .into_iter()
                .filter(|&object| {
                    self.state.objects[object.card as usize].is_card()
                        && !self.exiled_face_down(object)
                        && self.current_kinds(object.card) & 1 != 0
                        && self.object_mana_value(object.card) == value
                })
                .collect(),
            Some(
                LinkedExileMode::CopyCreatureUntilEndOfTurn
                | LinkedExileMode::BorrowCreatureAbilities,
            ) => {
                if !self.on_battlefield(source.card) || self.object_ref(source.card) != source {
                    return Vec::new();
                }
                self.linked_exile_for_item(&resolution.item)
                    .into_iter()
                    .filter(|object| {
                        let exiled = &self.state.objects[object.card as usize];
                        exiled.is_card()
                            && exiled.card.is_creature()
                            && !self.exiled_face_down(*object)
                    })
                    .collect()
            }
            Some(LinkedExileMode::CopyWhileAttached) => {
                let item = &resolution.item;
                let Some(event) = item.attachment_trigger.as_deref() else {
                    return Vec::new();
                };
                if !self.exact_attachment_event_is_live(event) {
                    return Vec::new();
                }
                self.state
                    .exile_links
                    .iter()
                    .filter(|link| {
                        let card = &self.state.objects[link.exiled.card as usize];
                        link.source == source
                            && link.ability_origin == item.source_ability_origin
                            && self.object_ref(link.exiled.card) == link.exiled
                            && card.zone == Zone::Exile
                            && card.is_card()
                            && card.card.is_creature()
                            && !self.exiled_face_down(link.exiled)
                    })
                    .map(|link| link.exiled)
                    .collect()
            }
            None => self.linked_exile_for_item(&resolution.item),
        }
    }

    pub(super) fn start_linked_exile_effect(
        &mut self,
        item: &SpellView,
        mode: LinkedExileMode,
    ) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        self.state
            .linked_choices
            .get_or_insert_default()
            .linked_exile_mode = Some(mode);
        let candidates = self.resolution_linked_exile_candidates(source.object);
        if candidates.is_empty()
            || mode == LinkedExileMode::CopyWhileAttached && candidates.len() == 1
        {
            self.state
                .linked_choices
                .as_mut()
                .or_rollback("linked choice")
                .linked_exile_mode = None;
            if let Some(&object) = candidates.first() {
                self.finish_linked_exile_effect(mode, object);
            }
            return false;
        }
        self.state.pending = Pending::LinkedExile {
            player: item.controller,
        };
        true
    }

    pub(super) fn may_decline_linked_exile_copy(&self) -> bool {
        self.state
            .linked_choices
            .as_ref()
            .and_then(|state| state.linked_exile_mode)
            == Some(LinkedExileMode::CopyCreatureUntilEndOfTurn)
    }

    pub(super) fn decline_linked_exile_copy(&mut self) {
        assert!(self.may_decline_linked_exile_copy());
        self.state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .linked_exile_mode = None;
        self.run_program();
    }

    pub(super) fn finish_linked_exile_effect(&mut self, mode: LinkedExileMode, object: ObjectRef) {
        let resolution = self.state.active_resolution_mut();
        let player = resolution.item.controller;
        match mode {
            LinkedExileMode::AssimilateCreature => {
                self.stage_assimilated_entry(object, player);
            }
            LinkedExileMode::ReturnCreatureAtManaValue { types, .. } => {
                let movement = self.return_adding_creature_types(
                    &self.state.active_resolution().item,
                    object.card,
                    types,
                    None,
                );
                self.stage_entries(vec![movement], None);
            }
            LinkedExileMode::ReturnCreature { plus_one, .. } => {
                self.state
                    .linked_choices
                    .as_mut()
                    .or_rollback("linked choice")
                    .linked_exile_selected = Some(object);
                let mut movement = self.entry_move(object.card, Zone::Battlefield, false);
                movement.controller = player;
                if plus_one != 0 {
                    movement.effect_counter = Some((CounterKind::PlusOne, plus_one));
                }
                self.stage_entries(vec![movement], None);
            }
            LinkedExileMode::CopyCreatureUntilEndOfTurn
            | LinkedExileMode::CopyCreatureAtManaValue(_) => {
                let source = resolution
                    .item
                    .source
                    .or_rollback("linked copy source")
                    .object;
                let deadline = if mode == LinkedExileMode::CopyCreatureUntilEndOfTurn {
                    CopyDeadline::EndOfTurn
                } else {
                    CopyDeadline::Permanent
                };
                let recipe = self.copiable_recipe(object);
                self.apply_temporary_copy(source, recipe, deadline);
            }
            LinkedExileMode::BorrowCreatureAbilities => {
                let item = resolution.item.clone();
                self.select_linked_creature_abilities(&item, object);
            }
            LinkedExileMode::CopyMutant => {
                let recipe = mutant_copy(self.state.objects[object.card as usize].card);
                self.stage_copy_creation(player, recipe, 1);
            }
            LinkedExileMode::CopyWhileAttached => {
                let event = resolution.item.attachment_trigger.as_deref().copied();
                if let Some(event) = event {
                    self.apply_attachment_event_copy(
                        &event,
                        CopyRecipe::new(self.state.objects[object.card as usize].card),
                    );
                }
            }
        }
    }

    pub(super) fn return_linked_creature_cards_with_keywords(
        &mut self,
        item: &SpellView,
        keywords: Keywords,
    ) {
        let Some(source) = item.source else { return };
        let moves = self
            .linked_exile_for_item(item)
            .into_iter()
            .filter(|r| {
                self.state.objects[r.card as usize].is_card() && self.current_kinds(r.card) & 1 != 0
            })
            .map(|r| {
                let mut movement = self.entry_move(r.card, Zone::Battlefield, false);
                movement.controller = item.controller;
                movement.keywords_after = Some((source.object, keywords));
                movement.keywords_after_permanent = true;
                movement
            })
            .collect();
        self.stage_entries(moves, None);
    }
    pub(super) fn return_other_linked_exile(&mut self, item: &SpellView) {
        let excluded = self
            .state
            .linked_choices
            .as_mut()
            .and_then(|state| state.linked_exile_selected.take());
        let moves = self
            .linked_exile_for_item(item)
            .into_iter()
            .filter(|object| Some(*object) != excluded)
            .map(|object| self.entry_move(object.card, Zone::Hand, false))
            .collect();
        self.stage_entries(moves, None);
    }

    pub(super) fn exile_opponent_until_nonland_linked(&mut self, item: &SpellView) {
        let player = item.controller.other();
        // Exile one card at a time. Stop at the first nonland that actually reached exile.
        while let Some(card) = self.top_library_card(player) {
            let events = self.move_objects_raw(&[card], Zone::Exile);
            self.remember_linked_exile_events(item, &events);
            let moved = events.iter().any(|event| event.moved);
            let nonland = events.iter().any(|event| {
                event.moved && event.destination == Zone::Exile && !event.before.card.is_land()
            });
            self.finish_zone_events(&events, &[]);
            if !moved || nonland {
                break;
            }
        }
    }

    pub(super) fn start_linked_exile_cast(&mut self, item: &SpellView, owned_paid: bool) -> bool {
        let mut remaining = self.linked_exile_for_item(item);
        if owned_paid {
            remaining
                .retain(|object| self.state.objects[object.card as usize].owner == item.controller);
        }
        if remaining.is_empty() {
            return false;
        }
        self.offer_resolution_casts(ResolutionFreeCasts {
            paid: owned_paid.then_some(cast_origins::ResolutionPaidCast::default()),
            ..ResolutionFreeCasts::new(item.controller, Zone::Exile, remaining, Some(1))
        });
        true
    }

    pub(super) fn return_graveyard_name_tapped(&mut self, item: &SpellView) {
        let Some(target) = item
            .targets
            .iter()
            .find(|&&bound| self.same_target_object(bound))
            .and_then(|bound| bound.object)
        else {
            return;
        };
        let name = self.object_name(target.card);
        let moves = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                object.zone == Zone::Graveyard
                    && object.owner == item.controller
                    && object.is_card()
                    && crate::card_names::same_name(self.object_name(*id as CardId), name)
            })
            .map(|(id, _)| self.entry_move(id as CardId, Zone::Battlefield, true))
            .collect();
        self.stage_entries(moves, None);
    }
}
