//! In-place face changes and exact physical-card entry effects.
use super::*;
use crate::cards::{PERMANENT_KINDS, StaticAbilityFragment, TransformationFilter};
use std::collections::HashMap;

#[cfg(feature = "test-support")]
thread_local! {
    static TRANSFORM_SUBTYPE_CHECKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
pub fn take_transform_subtype_checks() -> usize {
    TRANSFORM_SUBTYPE_CHECKS.replace(0)
}

fn transform_observer_has_subtype(result: &ObjectView, subtype: &str) -> bool {
    #[cfg(feature = "test-support")]
    TRANSFORM_SUBTYPE_CHECKS.set(TRANSFORM_SUBTYPE_CHECKS.get() + 1);
    result.has_subtype(subtype)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TransformBatch {
    choices: std::collections::VecDeque<TransformChoice>,
    objects: legality_work::Rows<TransformedPermanent>,
    watch: continuous_control::ControlWatch,
    previous: Option<Pending>,
    pub(super) resume: TransformResume,
    pub(super) day_changed: bool,
}
impl TransformBatch {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.choices.len() * std::mem::size_of::<TransformChoice>()
            + self.objects.len() * std::mem::size_of::<TransformedPermanent>()
            + self
                .objects
                .iter()
                .map(|event| std::mem::size_of_val(event.attachments.as_ref()))
                .sum::<usize>()
            + self.watch.owned_bytes()
            + self.previous.as_ref().map_or(0, Pending::owned_bytes)
            + match &self.resume {
                TransformResume::Entry {
                    enclosing_entry,
                    enclosing_replacement,
                    ..
                } => {
                    enclosing_entry.as_ref().map_or(0, |entry| entry.bytes())
                        + enclosing_replacement
                            .as_ref()
                            .map_or(0, |replacement| replacement.bytes())
                }
                _ => 0,
            }
    }
}
/// The attachment relationship at the start of a face change. The recipient
/// can stop being a creature, and as-transform actions can move attachments.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TransformedPermanent {
    object: ObjectRef,
    attachments: Box<[ObjectRef]>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum TransformResume {
    Caller,
    Program,
    UntapDesignation(Option<u64>),
    UntapPermanents,
    /// Completing this entry staged the transform. Its enclosing effect resumes
    /// after all choices and transform observers have seen the resulting face.
    Entry {
        completes_manifest: bool,
        enclosing_entry: Option<Box<entries::EntryBatch>>,
        enclosing_replacement: Option<Box<replacements::ReplacementState>>,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TransformChoice {
    pub(super) object: ObjectRef,
    pub(super) controller: Player,
    pub(super) origin: Option<u64>,
    pub(super) kind: TransformChoiceKind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TransformChoiceKind {
    AttachToPlayer,
    CopyLinkedCreature(Card),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct FaceChange {
    object: ObjectRef,
    serial: u64,
    chosen_opponent: Option<ChosenTransformOpponent>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ChosenTransformOpponent {
    player: Player,
    definition: Card,
    origin: Option<u64>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type Rows = Option<SharedVec<FaceChange>>;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &Rows) -> usize {
    rows.as_ref().map_or(0, |r| {
        std::mem::size_of::<Vec<FaceChange>>() + r.len() * std::mem::size_of::<FaceChange>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FaceView {
    pub physical_card: Card,
    pub back: bool,
    pub transforms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen_opponent: Option<Player>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn face_view(&self, object: ObjectRef, faces: CopyFaces) -> Option<FaceView> {
        if self.merged_permanent(object).is_some() {
            return None;
        }
        let CopyFaces::Double {
            physical_front,
            back_up,
            ..
        } = faces
        else {
            return None;
        };
        let change = self.face_change(object);
        Some(FaceView {
            physical_card: physical_front,
            back: back_up,
            transforms: change.map_or(0, |row| row.serial),
            chosen_opponent: change.and_then(|row| self.active_transform_opponent(row)),
        })
    }

    /// A natural transformed back uses its front's mana cost; copying that
    /// back face instead yields zero, even on another double-faced permanent.
    pub(super) fn object_mana_value(&self, id: CardId) -> u64 {
        ability_world::CharacteristicWorld::mana_value(self, id)
    }
    pub(super) fn physical_copy_faces(&self, object: ObjectRef) -> CopyFaces {
        let recipe = if let Some(row) = self.temporary_copy_row(object) {
            row.original_recipe
                .unwrap_or_else(|| CopyRecipe::new(self.physical_definition(object.card)))
        } else {
            self.copy_recipe(object)
                .unwrap_or_else(|| CopyRecipe::new(self.state.objects[object.card as usize].card))
        };
        recipe.face_structure()
    }
    pub(super) fn capture_delayed_transform_serial(&self, item: &mut SpellView) {
        let tracks_transform = item
            .triggered_ability()
            .program
            .iter()
            .any(|instruction| instruction.can_transform_source())
            || item.modes().is_some_and(|modes| {
                modes.iter().any(|mode| {
                    mode.program
                        .iter()
                        .any(|instruction| instruction.can_transform_source())
                })
            });
        item.source_transform = item
            .source
            .filter(|_| tracks_transform)
            .map(|source| self.transform_serial(source.object));
    }

    pub(super) fn capture_transform_stack_serial(&self, item: &mut SpellView) {
        let tracks_transform = if item.is_copy {
            // A copied ability gets a fresh timestamp when put on the stack.
            item.kind != StackKind::Spell && item.source_transform.is_some()
        } else if matches!(item.kind, StackKind::TriggeredAbility { .. })
            && item.source_transform.is_some()
        {
            // A delayed transform uses its creation timestamp (CR 701.27g).
            false
        } else {
            item.kind != StackKind::Spell
                && item.program().is_some_and(|(_, program)| {
                    program
                        .iter()
                        .any(|instruction| instruction.can_transform_source())
                })
        };
        if tracks_transform {
            item.source_transform = item
                .source
                .map(|source| self.transform_serial(source.object));
        }
    }
    pub(super) fn transform_serial(&self, object: ObjectRef) -> u64 {
        self.face_change(object).map_or(0, |row| row.serial)
    }
    fn face_change(&self, object: ObjectRef) -> Option<&FaceChange> {
        self.state
            .face_changes
            .as_ref()
            .and_then(|r| r.iter().find(|r| r.object == object))
    }
    fn active_transform_opponent(&self, row: &FaceChange) -> Option<Player> {
        let choice = row.chosen_opponent?;
        let source = self.state.objects.get(row.object.card as usize)?;
        (source.zone == Zone::Battlefield
            && source.generation == row.object.generation
            && source.card == choice.definition
            && self.copy_ability_origin(row.object) == choice.origin)
            .then_some(choice.player)
    }
    pub(super) fn forget_face_change(&mut self, object: ObjectRef) {
        if let Some(rows) = &mut self.state.face_changes {
            rows.retain(|r| r.object != object);
            if rows.is_empty() {
                self.state.face_changes = None;
            }
        }
    }
    pub(super) fn back_cast_available(&self, actor: Player, id: CardId, sorcery: bool) -> bool {
        let o = &self.state.objects[id as usize];
        let allowed = match o.zone {
            Zone::Hand => o.owner == actor && o.is_card(),
            Zone::Graveyard => self.has_graveyard_cast_face(actor, id, CastFace::Back),
            Zone::Exile => {
                self.can_play_exiled(actor, id)
                    || o.card.back_face().is_some_and(|definition| {
                        self.can_cast_exiled_face(actor, id, CastFace::Back, definition)
                    })
            }
            Zone::Library => o
                .card
                .back_face()
                .is_some_and(|definition| self.can_cast_library_face(actor, id, definition)),
            _ => false,
        };
        allowed
            && self.permitted_cast_available(
                actor,
                id,
                CastMethod::Normal,
                CastFace::Back,
                sorcery,
                false,
            )
    }
    /// Exile the resolving physical card and apply its added entry counter.
    pub(super) fn exile_source_return_transformed(
        &mut self,
        item: &SpellView,
        counter: CounterKind,
    ) {
        let Some(source) = item.source else {
            return;
        };
        if item.is_copy || source.card.back_face().is_none() {
            return;
        }
        if let Some(mut entry) =
            self.exile_for_source_return(source.object, Zone::Stack, true, None)
        {
            entry.effect_counter = Some((counter, 1));
            self.stage_entries(vec![entry], None);
        }
    }

    pub(super) fn exile_battlefield_source_return(
        &mut self,
        item: &SpellView,
        transformed: bool,
        under_owner: bool,
        entry_state: Option<crate::cards::SourceReturnState>,
    ) {
        use crate::cards::SourceReturnState;
        if let Some(source) = item.source
            && let Some(event) = self.exile_moving_source(source.object, Zone::Battlefield)
        {
            let entries: Vec<_> = event
                .objects_after()
                .filter_map(|object| {
                    if entry_state == Some(SourceReturnState::FaceDown) {
                        return self.public_exile_return_face_down(object);
                    }
                    let mut entry = self.source_return_entry(
                        object,
                        Zone::Exile,
                        transformed,
                        (!under_owner).then_some(item.controller),
                    )?;
                    entry.tapped |= entry_state == Some(SourceReturnState::Tapped);
                    Some(entry)
                })
                .collect();
            if let Some(frame) = self
                .state
                .resolving
                .as_mut()
                .and_then(|resolution| resolution.search_result.as_mut())
                .filter(|frame| frame.capture_next_entry)
            {
                frame.blink_companions = entries
                    .iter()
                    .skip(1)
                    .map(|entry| (entry.before.reference, None))
                    .collect();
            }
            self.stage_entries(entries, None);
        }
    }

    fn public_exile_return_face_down(&self, object: ObjectRef) -> Option<entries::EntryMove> {
        let exiled = self.state.objects.get(object.card as usize)?;
        if exiled.zone != Zone::Exile {
            return None;
        }
        self.face_down_entry(
            object,
            exiled.owner,
            manifest::FaceDownCause::OtherEffect,
            true,
        )
    }

    pub(super) fn return_graveyard_source_transformed(&mut self, item: &SpellView) {
        if let Some(source) = item.source
            && let Some(entry) = self.source_return_entry(
                source.object,
                Zone::Graveyard,
                true,
                Some(item.controller),
            )
        {
            self.stage_entries(vec![entry], None);
        }
    }

    /// Every surviving physical card from the exact public departure is a
    /// separate proposed entrant (CR 731.3c, 712.11a-b). Stage the proposals
    /// together so neither the first card nor its eligibility gates the rest.
    pub(super) fn departed_source_entries<'a>(
        &'a self,
        item: &'a SpellView,
        zone: Zone,
        transformed: bool,
        controller: Option<Player>,
    ) -> impl Iterator<Item = entries::EntryMove> + 'a {
        item.source_move
            .as_deref()
            .filter(|movement| {
                movement.origin == Zone::Battlefield
                    && movement.destination == zone
                    && item
                        .source
                        .is_some_and(|source| source.object == movement.before)
            })
            .into_iter()
            .flat_map(TriggerSourceMoveView::objects_after)
            .filter_map(move |object| {
                self.source_return_entry(object, zone, transformed, controller)
            })
    }

    pub(super) fn return_departed_source_transformed(
        &mut self,
        item: &SpellView,
        tapped: bool,
        counters: &'static [(CounterKind, u64)],
    ) {
        let entries: Vec<_> = self
            .departed_source_entries(item, Zone::Graveyard, true, None)
            .map(|mut entry| {
                entry.tapped = tapped;
                entry.effect_counters = counters;
                entry
            })
            .collect();
        if !entries.is_empty() {
            self.stage_entries(entries, None);
        }
    }

    pub(super) fn return_departed_source_transformed_under_control(&mut self, item: &SpellView) {
        let Some(movement) = item.source_move.as_deref() else {
            return;
        };
        if !matches!(movement.destination, Zone::Graveyard | Zone::Exile) {
            return;
        }
        let entries: Vec<_> = self
            .departed_source_entries(item, movement.destination, true, Some(item.controller))
            .collect();
        if !entries.is_empty() {
            self.stage_entries(entries, None);
        }
    }

    fn exile_for_source_return(
        &mut self,
        object: ObjectRef,
        origin: Zone,
        transformed: bool,
        controller: Option<Player>,
    ) -> Option<entries::EntryMove> {
        let event = self.exile_moving_source(object, origin)?;
        self.source_return_entry(event.after, Zone::Exile, transformed, controller)
    }

    pub(super) fn exile_moving_source(
        &mut self,
        object: ObjectRef,
        origin: Zone,
    ) -> Option<ZoneChange> {
        if self.object_ref(object.card) != object
            || self.state.objects[object.card as usize].zone != origin
        {
            return None;
        }
        let event = self.move_object(object.card, Zone::Exile);
        (event.moved && event.destination == Zone::Exile).then_some(event)
    }

    /// Craft pays by moving the source to exile before the ability resolves.
    /// Only the exile incarnation recorded by that payment can return.
    pub(super) fn return_crafted_source_transformed(&mut self, item: &SpellView) {
        let entries: Vec<_> = self
            .departed_source_entries(item, Zone::Exile, true, None)
            .map(|mut entry| {
                entry.craft_materials = item
                    .craft_materials
                    .as_deref()
                    .map(|rows| Box::new(rows.as_slice().into()));
                entry
            })
            .collect();
        if !entries.is_empty() {
            self.stage_entries(entries, None);
        }
    }

    /// The zone change has restored printed identity. Project the entering face
    /// for replacements and choices while retaining the actual pre-entry view.
    pub(super) fn source_return_entry(
        &self,
        object: ObjectRef,
        origin: Zone,
        transformed: bool,
        controller: Option<Player>,
    ) -> Option<entries::EntryMove> {
        let card = &self.state.objects[object.card as usize];
        if self.object_ref(object.card) != object || card.zone != origin || !card.is_card() {
            return None;
        }
        let front = card.card.front_face();
        let face = if transformed {
            // CR 712.11a applies to both modal and nonmodal double-faced cards.
            front.back_face()?
        } else {
            front
        };
        if face.kind_mask() & PERMANENT_KINDS == 0 {
            return None;
        }

        let mut entry = self.entry_move(object.card, Zone::Battlefield, false);
        entry.controller = controller.unwrap_or(card.owner);
        if transformed {
            entry.project_printed_face(face);
        }
        Some(entry)
    }

    pub(super) fn transformable_source(&self, item: &SpellView) -> Option<ObjectRef> {
        let object = item.source?.object;
        (item.source_transform == Some(self.transform_serial(object))
            && self.can_transform_permanent(object))
        .then_some(object)
    }
    pub(super) fn transform_source(&mut self, item: &SpellView) {
        if let Some(object) = self.transformable_source(item) {
            self.transform_permanent(object);
        }
    }
    pub(super) fn transformable_entering_permanent(&self, item: &SpellView) -> Option<ObjectRef> {
        item.entering_object
            .filter(|&object| self.can_transform_in_resolution(item, object))
    }
    pub(super) fn transform_target(&mut self, item: &SpellView) {
        if let Some(object) = item.targets.iter().find_map(|bound| match bound.target {
            Target::Card(_) => bound.object,
            _ => None,
        }) && self.can_transform_in_resolution(item, object)
        {
            self.transform_permanent(object);
        }
    }
    pub(super) fn transformation_candidate(
        &self,
        item: &SpellView,
        object: ObjectRef,
        filter: TransformationFilter,
    ) -> bool {
        self.can_transform_in_resolution(item, object)
            && self.transformation_filter_matches(item, object, filter)
    }
    pub(super) fn transformation_filter_matches(
        &self,
        item: &SpellView,
        object: ObjectRef,
        filter: TransformationFilter,
    ) -> bool {
        self.on_battlefield(object.card)
            && self.object_ref(object.card) == object
            && self.battlefield_filter_matches(filter.permanents, item.controller, object.card)
            && (!filter.tokens_only || self.state.objects[object.card as usize].is_token())
    }
    pub(super) fn can_transform_in_resolution(&self, item: &SpellView, object: ObjectRef) -> bool {
        // CR 701.27g applies only when the transforming permanent is the
        // ability's source. Other targets may have transformed in response.
        self.can_transform_permanent(object)
            && (item.kind == StackKind::Spell
                || item.source.is_none_or(|source| source.object != object)
                || item.source_transform == Some(self.transform_serial(object)))
    }
    pub(super) fn can_transform_permanent(&self, object: ObjectRef) -> bool {
        self.unbound_transform_face(object).is_some()
    }
    pub(super) fn unbound_transform_face(&self, object: ObjectRef) -> Option<Card> {
        if self.live_bound_face(object.card).is_some() {
            return None;
        }
        self.permanent_transform_face(object)
    }
    pub(super) fn permanent_transform_face(&self, object: ObjectRef) -> Option<Card> {
        if !self.on_battlefield(object.card)
            || self.object_ref(object.card) != object
            || self.is_face_down(object)
        {
            return None;
        }
        let (_, other) = self.physical_copy_faces(object).turned()?;
        if other.kind_mask() & PERMANENT_KINDS == 0 {
            return None;
        }
        // CR 303.4m: use the exact attached object. A blanked provider no
        // longer prohibits transforming, and another Aura can do so instead.
        if !self.state.attachment_sources.is_empty()
            && ability_evaluation::attached_objects(self, object).any(|attachment| {
                self.active_rule_fragment(attachment, |fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::EnchantedCreatureCannotTransform
                    )
                })
            })
        {
            return None;
        }
        Some(other)
    }
    pub(super) fn transform_permanent(&mut self, object: ObjectRef) {
        let change = ability_evaluation::during_visit(self, || {
            let other = self.unbound_transform_face(object)?;
            Some((self.observe_transform_start(object), other))
        });
        let Some((event, other)) = change else {
            return;
        };
        let controller = self.state.objects[object.card as usize].controller;
        let control_watch = self.freeze_control_watch();
        self.change_permanent_face(object, other);
        if let Some(choice) = self.apply_as_transform(object, controller) {
            self.stage_transform_choices(vec![choice], vec![event], control_watch);
            return;
        }
        self.refresh_controllers_after(Some(control_watch));
        self.refresh_combat_battle_types();
        self.queue_transform_triggers([event]);
    }
    pub(super) fn transform_permanents(&mut self, objects: &[ObjectRef]) {
        if objects.is_empty() {
            return;
        }
        if let [object] = objects {
            self.transform_permanent(*object);
            return;
        }

        self.transform_eligible_batch(objects, false);
    }

    pub(super) fn transform_eligible_batch(
        &mut self,
        objects: &[ObjectRef],
        bound_transition: bool,
    ) {
        // Eligibility and each opposite face are fixed before any flip.
        // Every recipient acquires its new face before transform observers
        // see the resulting battlefield.
        let changes: Vec<_> = ability_evaluation::during_visit(self, || {
            objects
                .iter()
                .filter_map(|&object| {
                    if !bound_transition && self.live_bound_face(object.card).is_some() {
                        return None;
                    }
                    let other = self.permanent_transform_face(object)?;
                    let controller = self.state.objects[object.card as usize].controller;
                    Some((self.observe_transform_start(object), other, controller))
                })
                .collect()
        });
        if changes.is_empty() {
            return;
        }
        let control_watch = self.freeze_control_watch();
        for (event, other, _) in &changes {
            self.change_permanent_face(event.object, *other);
        }
        let choices: Vec<_> = changes
            .iter()
            .filter_map(|(event, _, controller)| self.apply_as_transform(event.object, *controller))
            .collect();
        if !choices.is_empty() {
            self.stage_transform_choices(
                choices,
                changes.into_iter().map(|(event, _, _)| event).collect(),
                control_watch,
            );
            return;
        }
        self.refresh_controllers_after(Some(control_watch));
        self.refresh_combat_battle_types();
        self.queue_transform_triggers(changes.into_iter().map(|(event, _, _)| event));
    }

    fn observe_transform_start(&self, object: ObjectRef) -> TransformedPermanent {
        let attachments =
            if !self.state.attachment_sources.is_empty() && self.is_creature(object.card) {
                // CR 301.5f also permits an attaching permanent that is not itself Equipment.
                ability_evaluation::attached_objects(self, object)
                    .map(|attachment| self.object_ref(attachment))
                    .collect()
            } else {
                Box::default()
            };
        TransformedPermanent {
            object,
            attachments,
        }
    }

    fn change_permanent_face(&mut self, object: ObjectRef, other: Card) {
        let serial = self
            .transform_serial(object)
            .checked_add(1)
            .capacity("transform count exhausted");
        self.forget_face_change(object);
        self.state
            .face_changes
            .get_or_insert_default()
            .push(FaceChange {
                object,
                serial,
                chosen_opponent: None,
            });
        self.turn_merged_component(object, other);
        if !self.transform_under_temporary_copy(object, other) {
            self.forget_hand_size_source(object);
            self.remove_face_providers(object.card);
            self.state.objects[object.card as usize].card = other;
            if let Some(mut recipe) = self.copy_recipe(object) {
                assert_eq!(recipe.turn_face(), Some(other));
                self.set_copy_recipe(object, recipe);
            }
            self.register_battlefield_providers(object.card);
            self.retimestamp_self_granted_statics(object);
        }
    }
    fn apply_as_transform(
        &mut self,
        object: ObjectRef,
        controller: Player,
    ) -> Option<TransformChoice> {
        // CR 701.27i uses the resulting characteristics within this event,
        // before publishing the transform to observers.
        let definition = self.state.objects[object.card as usize].card;
        if let Some(effect) = definition.as_transform_effect()
            && ability_world::CharacteristicWorld::printed_abilities_available(self, object.card)
        {
            match effect {
                crate::cards::AsTransformEffect::CreateEmblem(factory) => {
                    self.create_emblem_object(controller, factory, self.text_at(object));
                }
                crate::cards::AsTransformEffect::CopyLinkedCreatureWithFaceName { .. } => {
                    let choice = TransformChoice {
                        object,
                        controller,
                        origin: self.copy_ability_origin(object),
                        kind: TransformChoiceKind::CopyLinkedCreature(definition),
                    };
                    if !self.transform_copy_candidates(choice).is_empty() {
                        return Some(choice);
                    }
                    // No linked creature card exists, so the counter count is zero.
                }
                crate::cards::AsTransformEffect::AttachToPlayer => {
                    if [Player::P0, Player::P1].into_iter().any(|player| {
                        ability_world::player_aura_can_enchant(
                            self,
                            definition,
                            self.object_name(object.card),
                            controller,
                            player,
                        )
                    }) {
                        return Some(TransformChoice {
                            object,
                            controller,
                            origin: self.copy_ability_origin(object),
                            kind: TransformChoiceKind::AttachToPlayer,
                        });
                    }
                }
                crate::cards::AsTransformEffect::ChooseOpponent => {
                    // The engine has exactly two player seats, so this mandatory
                    // nontargeted choice has one result.
                    let choice = ChosenTransformOpponent {
                        player: controller.other(),
                        definition,
                        origin: self.copy_ability_origin(object),
                    };
                    self.state
                        .face_changes
                        .as_mut()
                        .or_rollback("face changes")
                        .iter_mut()
                        .find(|row| row.object == object)
                        .or_rollback("apply as transform")
                        .chosen_opponent = Some(choice);
                }
            }
        }
        None
    }
    fn stage_transform_choices(
        &mut self,
        mut choices: Vec<TransformChoice>,
        objects: Vec<TransformedPermanent>,
        watch: continuous_control::ControlWatch,
    ) {
        linear::order(&mut choices, |c| {
            u128::from(c.controller != self.state.active)
        });
        assert!(self.state.transform_choices.is_none());
        self.state.transform_choices = Some(Box::new(TransformBatch {
            choices: choices.into(),
            objects: objects.into(),
            watch,
            previous: None,
            resume: TransformResume::Caller,
            day_changed: false,
        }));
    }
    pub(super) fn current_transform_choice(&self) -> Option<TransformChoice> {
        self.state
            .transform_choices
            .as_ref()?
            .choices
            .front()
            .copied()
    }
    pub(super) fn visit_transform_actions(&self, emit: &mut dyn FnMut(Action) -> bool) -> bool {
        let Some(c) = self.current_transform_choice() else {
            return false;
        };
        match c.kind {
            TransformChoiceKind::CopyLinkedCreature(_) => self
                .transform_copy_candidates(c)
                .into_iter()
                .any(|object| emit(Action::ChooseTransformCopy { object })),
            TransformChoiceKind::AttachToPlayer => {
                [Player::P0, Player::P1].into_iter().any(|player| {
                    ability_world::player_aura_can_enchant(
                        self,
                        self.state.objects[c.object.card as usize].card,
                        self.object_name(c.object.card),
                        c.controller,
                        player,
                    ) && emit(Action::ChooseAuraPlayerAttachment { player })
                })
            }
        }
    }
    pub(super) fn finish_transform_choice(&mut self, action: Action) {
        let batch = self
            .state
            .transform_choices
            .as_mut()
            .or_rollback("transform choices");
        let c = batch.choices.pop_front().or_rollback("pop front");
        self.state.pending = batch
            .previous
            .take()
            .or_rollback("presented transform choice");
        match (c.kind, action) {
            (
                TransformChoiceKind::CopyLinkedCreature(definition),
                Action::ChooseTransformCopy { object },
            ) => {
                self.copy_linked_creature_as_transform(c, definition, object);
            }
            (
                TransformChoiceKind::AttachToPlayer,
                Action::ChooseAuraPlayerAttachment { player },
            ) => {
                if self.state.objects[c.object.card as usize].attached_to_player != Some(player) {
                    self.unattach(c.object);
                    self.retimestamp_live_static_source(c.object);
                    self.retimestamp_hand_size_source(c.object);
                    self.state.objects[c.object.card as usize].attached_to_player = Some(player);
                }
            }
            _ => unreachable!("validated transform choice"),
        }
    }
    fn transform_copy_candidates(&self, choice: TransformChoice) -> Vec<ObjectRef> {
        self.linked_exile_for_cohort(choice.object, choice.origin, None)
            .into_iter()
            .filter(|&r| {
                self.state.objects[r.card as usize].is_card()
                    && !self.exiled_face_down(r)
                    && self.current_kinds(r.card) & 1 != 0
            })
            .collect()
    }

    fn copy_linked_creature_as_transform(
        &mut self,
        choice: TransformChoice,
        definition: Card,
        selected: ObjectRef,
    ) {
        let Some(crate::cards::AsTransformEffect::CopyLinkedCreatureWithFaceName {
            exceptions,
            legendary,
            counter,
        }) = definition.as_transform_effect()
        else {
            unreachable!("captured as-transform copy ability");
        };
        // Capture both values before the new layer replaces the source's ability origin.
        let candidates = self.transform_copy_candidates(choice);
        let amount =
            u64::try_from(candidates.len()).capacity("linked creature counter count exhausted");
        if candidates.contains(&selected) {
            let mut recipe = self.copiable_recipe(selected).with_exceptions(exceptions);
            let overrides = recipe.overrides.get_or_insert(CopyOverrides::NONE);
            overrides.name = Some(definition.name());
            if legendary {
                overrides.legendary = Some(true);
            }
            self.apply_temporary_copy(choice.object, recipe, CopyDeadline::Permanent);
        }
        self.effect_counter_by(
            choice.object.card,
            counter,
            amount,
            choice.controller,
            replacements::ResumeMode::Pending,
        );
    }
    /// All choices belong to one transforming event. Publish the resulting
    /// battlefield to observers before the caller resumes its next instruction.
    pub(super) fn advance_transform_choices(&mut self) -> bool {
        if self.state.replacements.is_some() {
            return false;
        }
        if let Some(c) = self.current_transform_choice() {
            let b = self
                .state
                .transform_choices
                .as_mut()
                .or_rollback("transform choices");
            b.previous.get_or_insert_with(|| self.state.pending.clone());
            self.state.pending = Pending::AsTransform {
                player: c.controller,
            };
            return true;
        }
        let Some(b) = self.state.transform_choices.take() else {
            return false;
        };
        self.refresh_controllers_after(Some(b.watch));
        self.refresh_combat_battle_types();
        self.queue_transform_triggers(b.objects);
        if b.day_changed {
            self.day_night_changed_triggers();
        }
        match b.resume {
            TransformResume::Entry {
                completes_manifest,
                enclosing_entry,
                enclosing_replacement,
            } => {
                if self.resume_after_entry(
                    completes_manifest,
                    enclosing_entry,
                    enclosing_replacement,
                    true,
                ) {
                    return true;
                }
            }
            TransformResume::Caller => (),
            TransformResume::Program => self.run_program(),
            TransformResume::UntapDesignation(casts) => self.finish_untap_designation(casts),
            TransformResume::UntapPermanents => self.finish_untap_after_transforms(),
        }
        self.state.transform_choices.is_some() && self.advance_transform_choices()
    }
    pub(super) fn chosen_player_loss_triggers(&mut self, lost: [bool; 2]) {
        let loser = match lost {
            [true, false] => Player::P0,
            [false, true] => Player::P1,
            // A simultaneous loss is a draw (CR 104.4a and 603.9).
            _ => return,
        };
        let sources: Vec<_> = self
            .state
            .face_changes
            .as_ref()
            .into_iter()
            .flat_map(|rows| rows.iter())
            .filter(|row| self.active_transform_opponent(row) == Some(loser))
            .map(|row| self.object_view(row.object.card))
            .collect();
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::ChosenPlayerLosesGame
                    && self.queue_trigger(&source, index)
                {
                    self.state.pending_trigger_mut().event_player = Some(loser);
                }
            }
        }
        // The last opponent's loss ends a two-player game immediately.
        // These observed triggers never reach a priority window (CR 104.2a).
    }
    fn queue_transform_triggers(&mut self, events: impl IntoIterator<Item = TransformedPermanent>) {
        let (transformed, observers) = ability_evaluation::during_visit(self, || {
            let transformed = events
                .into_iter()
                .map(|event| {
                    let result = self.object_view(event.object.card);
                    (event, result)
                })
                .collect::<Vec<_>>();
            let ids: Vec<_> = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(id, source)| {
                    let id = id as CardId;
                    (source.zone == Zone::Battlefield
                        && self.has_trigger(id, |ability| {
                            matches!(ability.condition.event(),
                        TriggerCondition::ControlledPermanentTransforms { .. }
                            | TriggerCondition::ControlledPermanentTransformsOrEntersTransformed
                            | TriggerCondition::ControlledNonHumanCreatureTransforms
                    )
                        }))
                    .then_some(id)
                })
                .collect();
            (transformed, self.indexed_trigger_sources(&ids))
        });

        // A failed subtype condition needs one check per result, even when
        // many sources have the same condition.
        let mut ordinary = [None, None];
        let mut nonhuman = [Vec::new(), Vec::new()];
        let mut order = 0usize;
        for (source, grant) in &observers {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                let seat = source.controller.index();
                let ability_ref = (source, index, *grant);
                let subtype = match ability.condition.event() {
                    TriggerCondition::ControlledPermanentTransforms { subtype } => subtype,
                    TriggerCondition::ControlledPermanentTransformsOrEntersTransformed => None,
                    TriggerCondition::ControlledNonHumanCreatureTransforms => {
                        nonhuman[seat].push(ability_ref);
                        continue;
                    }
                    _ => continue,
                };
                ordinary[seat]
                    .get_or_insert_with(HashMap::new)
                    .entry(subtype)
                    .or_insert_with(Vec::new)
                    .push((order, ability_ref));
                order += 1;
            }
        }

        let mut ordered = Vec::new();
        for (event, result) in transformed {
            for (index, ability) in result.trigger_templates() {
                if matches!(
                    ability.condition.event(),
                    TriggerCondition::SelfTransforms | TriggerCondition::SelfEntersOrTransforms
                ) {
                    self.queue_trigger(&result, index);
                }
            }
            let seat = result.controller.index();
            let mut matching = ordinary[seat].iter().flat_map(HashMap::iter).filter_map(
                |(&subtype, observers)| {
                    subtype
                        .is_none_or(|subtype| transform_observer_has_subtype(&result, subtype))
                        .then_some(observers)
                },
            );
            let first = matching.next().map_or(&[][..], Vec::as_slice);
            let matching = if let Some(second) = matching.next() {
                // The groups are individually ordered. Restore the original
                // source and ability order only when multiple groups match.
                ordered.clear();
                ordered.extend(
                    first
                        .iter()
                        .chain(second)
                        .chain(matching.flatten())
                        .copied(),
                );
                linear::order(&mut ordered, |(order, _)| *order as u128);
                ordered.as_slice()
            } else {
                first
            };
            for &(_, (source, index, grant)) in matching {
                self.queue_transform_observer(source, index, grant, &result);
            }
            if !nonhuman[seat].is_empty() && result.is_creature() && !result.has_subtype("Human") {
                for &(source, index, grant) in &nonhuman[seat] {
                    self.queue_transform_observer(source, index, grant, &result);
                }
            }

            // The link is frozen before the change. The packet and the
            // source's effective ability use the completed event's battlefield.
            let attached: Vec<_> = event
                .attachments
                .iter()
                .filter_map(|&attachment| {
                    (self.on_battlefield(attachment.card)
                        && self.object_ref(attachment.card) == attachment
                        && self.has_trigger(attachment.card, |ability| {
                            ability.condition.event()
                                == TriggerCondition::EquippedCreatureTransforms
                        }))
                    .then_some(attachment.card)
                })
                .collect();
            for (source, grant) in self.indexed_trigger_sources(&attached) {
                for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                    if ability.condition.event() == TriggerCondition::EquippedCreatureTransforms {
                        self.queue_transform_observer(&source, index, grant, &result);
                    }
                }
            }
        }
    }

    fn queue_transform_observer(
        &mut self,
        source: &ObjectView,
        index: usize,
        grant: Option<AttachmentTriggerView>,
        result: &ObjectView,
    ) {
        if self.queue_trigger_from(source, index, grant.map(Box::new)) {
            self.state
                .pending_trigger_mut()
                .set_event_object(EventObjectView {
                    object: result.reference,
                    facts: EventObjectFacts::Controller(result.controller),
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                });
        }
    }
    pub(super) fn remove_face_providers(&mut self, id: CardId) {
        self.forget_expend_source(id);
        self.forget_bend_source(id);
        self.forget_bound_source(id);
        self.forget_trigger_multiplier_source(id);
        self.forget_activation_observer(id);
        self.forget_ability_target_source(id);
        self.forget_control_change_source(id);
        self.forget_spell_counter_source(id);
        let reference = self.object_ref(id);
        // Keep recipient effects and counters: only the old face's intrinsic providers change.
        if let Some(roles) = &mut self.state.roles {
            roles
                .base_stats
                .retain(|r| !(r.static_source && r.source == reference));
            roles.live_static.retain(|r| r.source != reference);
            roles.ability_timestamps.retain(|r| r.source != reference);
            roles.ability_removal_sources.retain(|r| *r != reference);
            roles.characteristic_sources.retain(|r| *r != reference);
        }
        if let Some(data) = &mut self.state.explore_data {
            data.sources.retain(|&source| source != id);
        }
        if let Some(data) = &mut self.state.evidence_data {
            data.sources.retain(|&source| source != id);
        }
        self.state.token_replacement_sources.forget(id);
        self.state.discard_sources.forget(id);
        self.state.scry_sources.forget(id);
        self.state.investigate_sources.forget(id);
        self.state.entry_observers.forget(id);
        for rows in [
            &mut self.state.static_sources,
            &mut self.state.cast_sources,
            &mut self.state.attack_sources,
            &mut self.state.tap_sources,
            &mut self.state.damage_sources,
            &mut self.state.draw_sources,
            &mut self.state.step_sources,
            &mut self.state.life_sources,
            &mut self.state.counter_sources,
            &mut self.state.death_sources,
            &mut self.state.attachment_sources,
        ] {
            rows.retain(|source| *source != id);
        }
    }
}
