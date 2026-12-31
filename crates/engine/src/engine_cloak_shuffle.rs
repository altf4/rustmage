//! Fresh public identities for cards moved by private face-down choices.
use super::*;
use std::num::NonZeroU32;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn face_up_disguise_creature(&self, player: Player, object: ObjectRef) -> bool {
        self.state
            .objects
            .get(object.card as usize)
            .is_some_and(|row| {
                row.zone == Zone::Battlefield
                    && row.generation == object.generation
                    && row.controller == player
                    && !self.is_face_down(object)
                    && row.card.disguise_spec().is_some()
                    && self.is_creature(object.card)
                    && self.printed_abilities_available(object.card)
            })
    }

    pub(super) fn finish_exiling_face_up_disguise_creatures(&mut self) {
        let resolution = self.state.active_resolution_mut();
        let player = resolution.item.controller;
        let choice = resolution.choice.take().or_rollback("pending choice");
        let mut ids: Vec<_> = choice.selected[player.index()]
            .iter()
            .copied()
            .filter(|&object| self.face_up_disguise_creature(player, object))
            .map(|object| object.card)
            .collect();
        if ids.is_empty() {
            return;
        }
        ids.sort_unstable();
        let cohort = self.exile_face_down_pile(&ids);
        self.state.active_resolution_mut().remembered_objects =
            (!cohort.is_empty()).then(|| cohort.into());
    }

    fn exile_face_down_pile(&mut self, ids: &[CardId]) -> Vec<ObjectRef> {
        let sources = self.death_trigger_sources();
        let events = self.move_objects_raw(ids, Zone::Exile);
        let cohort: Vec<_> = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Exile && event.was_card)
            .flat_map(ZoneChange::objects_after)
            .filter(|&object| {
                self.object_ref(object.card) == object
                    && self.state.objects[object.card as usize].zone == Zone::Exile
                    && self.state.objects[object.card as usize].is_card()
            })
            .collect();
        for &object in &cohort {
            self.remember_face_down_exile(object, 0, None);
        }
        self.group_face_down_exiles(cohort.iter().copied());
        self.finish_zone_events(&events, &sources);
        cohort
    }

    pub(super) fn manifest_shuffled_source_and_top(&mut self, item: &SpellView) {
        let mut ids = Vec::with_capacity(2);
        if let Some(source) = item.source
            && self.on_battlefield(source.id)
            && self.object_ref(source.id) == source.object
        {
            ids.push(source.id);
        }
        ids.extend(self.top_library_card(item.controller));
        self.manifest_exile_pile(item.controller, &ids);
    }

    pub(super) fn manifest_shuffled_graveyard_creatures(
        &mut self,
        controller: Player,
        owner: Player,
    ) {
        let ids: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, card)| {
                card.zone == Zone::Graveyard
                    && card.owner == owner
                    && card.is_card()
                    && self.is_creature(*id as CardId)
            })
            .map(|(id, _)| id as CardId)
            .collect();
        self.manifest_exile_pile(controller, &ids);
    }

    fn manifest_exile_pile(&mut self, controller: Player, ids: &[CardId]) {
        if ids.is_empty() {
            return;
        }
        let mut pile = self.exile_face_down_pile(ids);
        self.state.rng.shuffle(&mut pile);
        // All cards come from exile, so the pile enters simultaneously. New
        // public slots prevent earlier card IDs from disclosing the shuffle.
        let moves: Vec<_> = pile
            .into_iter()
            .filter_map(|object| {
                self.hidden_face_down_entry(object, controller, FaceDownCause::Manifest)
            })
            .collect();
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
    }

    pub(super) fn cloak_shuffled_remembered_exile(&mut self, controller: Player) {
        let Some(cohort) = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .remembered_objects
            .take()
        else {
            return;
        };
        let mut pile: Vec<_> = cohort
            .iter()
            .copied()
            .filter(|&object| {
                self.state.objects[object.card as usize].zone == Zone::Exile
                    && self.object_ref(object.card) == object
                    && self.exiled_face_down(object)
            })
            .collect();
        self.state.rng.shuffle(&mut pile);
        self.stage_hidden_cloaks(controller, pile);
    }

    /// The caller has already concealed the exact exile cards or private hand
    /// choice. Allocate fresh slots before any entry choices can be observed.
    pub(super) fn stage_hidden_cloaks(
        &mut self,
        controller: Player,
        objects: impl IntoIterator<Item = ObjectRef>,
    ) {
        let moves: Vec<_> = objects
            .into_iter()
            .filter_map(|object| self.hidden_cloak_entry(object, controller))
            .collect();
        if moves.is_empty() {
            self.cloak_one(None, controller, false);
        } else {
            self.stage_entries(moves, None);
        }
    }

    pub(super) fn hidden_cloak_entry(
        &mut self,
        object: ObjectRef,
        controller: Player,
    ) -> Option<entries::EntryMove> {
        self.hidden_face_down_entry(object, controller, FaceDownCause::Cloak)
    }

    pub(super) fn hidden_face_down_entry(
        &mut self,
        object: ObjectRef,
        controller: Player,
        cause: FaceDownCause,
    ) -> Option<entries::EntryMove> {
        let (fresh, old) =
            self.fresh_hidden_card_slot(object, cause == FaceDownCause::ArtifactCreature)?;
        let mut movement = self
            .face_down_entry(fresh, controller, cause, false)
            .or_rollback("validated hidden face-down card");
        movement
            .face_down
            .as_mut()
            .or_rollback("face down")
            .obscured_origin = Some(old);
        Some(movement)
    }

    fn fresh_hidden_card_slot(
        &mut self,
        original: ObjectRef,
        obscure_known_hand: bool,
    ) -> Option<(ObjectRef, NonZeroU32)> {
        let card = self.state.objects.get(original.card as usize)?;
        let origin = card.zone;
        let owner = card.owner;
        let hidden = match origin {
            Zone::Hand => obscure_known_hand || !self.state.known_hand.contains(&original),
            Zone::Library => true,
            Zone::Exile => self.exiled_face_down(original),
            _ => false,
        };
        if card.generation != original.generation || !card.is_card() || !hidden {
            return None;
        }
        let old = NonZeroU32::new(
            original
                .card
                .checked_add(1)
                .capacity("hidden card slot exhausted"),
        )
        .or_rollback("fresh hidden card slot");
        let fresh = self.duplicate_hidden_slot(original, 0);
        if origin == Zone::Library {
            self.replace_hidden_library_slot(owner, original.card, fresh.card);
        }
        self.state.objects[original.card as usize].zone = Zone::Outside;
        self.copy_face_down_exile_knowledge(original, fresh);
        Some((fresh, old))
    }

    fn duplicate_hidden_slot(&mut self, original: ObjectRef, generation: u64) -> ObjectRef {
        let mut card = self.state.objects[original.card as usize].clone();
        debug_assert_eq!(card.generation, original.generation);
        // The new generation cannot disclose the old object's movement history.
        card.generation = generation;
        let id = CardId::try_from(self.state.objects.len()).capacity("object capacity exhausted");
        self.state.objects.push(card);
        ObjectRef {
            card: id,
            generation,
        }
    }

    pub(super) fn conceal_stack_arrival(&mut self, arrival: ObjectRef) -> ObjectRef {
        debug_assert_eq!(self.state.objects[arrival.card as usize].zone, Zone::Stack);
        let public = self.duplicate_hidden_slot(arrival, 1);
        self.retire_hidden_slot(arrival);
        public
    }

    fn replace_hidden_library_slot(&mut self, owner: Player, old: CardId, fresh: CardId) {
        let slot = self.state.players[owner.index()]
            .library
            .iter_mut()
            .rfind(|slot| **slot == old)
            .or_rollback("hidden library card has a slot");
        *slot = fresh;
    }

    pub(super) fn finish_hidden_card_identity(
        &mut self,
        old: NonZeroU32,
        fresh: ObjectRef,
        origin: Zone,
        moved: bool,
    ) {
        let original = self.object_ref(old.get() - 1);
        let restored = !moved
            && self.object_ref(fresh.card) == fresh
            && self.state.objects[fresh.card as usize].zone == origin;
        let retired = if restored {
            let owner = self.state.objects[original.card as usize].owner;
            self.state.objects[original.card as usize].zone = origin;
            if origin == Zone::Library {
                self.replace_hidden_library_slot(owner, fresh.card, original.card);
            }
            self.copy_face_down_exile_knowledge(fresh, original);
            fresh
        } else {
            original
        };
        self.retire_hidden_slot(retired);
    }

    fn retire_hidden_slot(&mut self, retired: ObjectRef) {
        self.reveal_hideaway_object(retired);
        // On an actual move, the old fresh exile reference remains hidden
        // through event dispatch, which then prunes the obsolete record.
        let object = &mut self.state.objects[retired.card as usize];
        object.zone = Zone::Outside;
        object.generation = object
            .generation
            .checked_add(1)
            .capacity("object generation exhausted");
        object.copy_kind = CopyKind::Card;
    }
}
