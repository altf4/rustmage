//! Exact-incarnation attachment links and continuous Equipment bonuses.
use super::*;
use crate::cards::{StaticAbilityFragment, TriggeredAbility};

#[cfg(feature = "test-support")]
thread_local! {
    static LIVE_ATTACHMENT_RULE_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_live_attachment_rule_rows() -> usize {
        LIVE_ATTACHMENT_RULE_ROWS.replace(0)
    }
}

/// Phasing preserves the source's latest attachment, including a move since the trigger.
pub(super) fn current_or_last_attachment(
    objects: &legality_work::object_store::Table,
    source: ObjectRef,
    last_attachment: Option<ObjectRef>,
) -> Option<ObjectRef> {
    if let Some(object) = objects.get(source.card as usize)
        && object.generation == source.generation
        && matches!(object.zone, Zone::Battlefield | Zone::PhasedOut)
    {
        object.attached_to
    } else {
        last_attachment
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// CR303.4b: attachment, irrespective of Aura controller or pending SBA,
    /// defines enchanted. Equipment and stale recipient incarnations do not.
    pub(super) fn is_enchanted(&self, id: CardId) -> bool {
        ability_world::CharacteristicWorld::enchanted(self, id)
    }

    pub(super) fn is_enchanted_or_enchantment(&self, id: CardId) -> bool {
        ability_world::CharacteristicWorld::enchanted_or_enchantment(self, id)
    }

    pub(super) fn live_attachments_with<'a>(
        &'a self,
        recipient: ObjectRef,
        predicate: impl Fn(&crate::cards::StaticAbilityFragment) -> bool + Copy + 'a,
    ) -> impl Iterator<Item = CardId> + 'a {
        let providers = (!self.state.attachment_sources.is_empty())
            .then(|| ability_evaluation::contributor_providers(self))
            .flatten();
        let fallback = if providers.is_none() {
            self.state.attachment_sources.as_slice()
        } else {
            &[]
        };
        fallback
            .iter()
            .copied()
            .chain(
                providers
                    .into_iter()
                    .flat_map(move |index| index.attachment_ids(recipient)),
            )
            .filter(move |&id| {
                #[cfg(feature = "test-support")]
                LIVE_ATTACHMENT_RULE_ROWS.set(LIVE_ATTACHMENT_RULE_ROWS.get().saturating_add(1));
                let attachment = &self.state.objects[id as usize];
                attachment.zone == Zone::Battlefield
                    && attachment.attached_to == Some(recipient)
                    && self.active_rule_fragment(id, predicate)
            })
    }

    pub(super) fn live_equipment_links(&self) -> impl Iterator<Item = (ObjectRef, ObjectRef)> + '_ {
        self.state
            .attachment_sources
            .iter()
            .copied()
            .filter_map(|id| {
                let recipient = self.state.objects[id as usize].attached_to?;
                (self.on_battlefield(id)
                    && self.on_battlefield(recipient.card)
                    && self.object_ref(recipient.card) == recipient
                    && ability_world::CharacteristicWorld::is_equipment(self, id))
                .then(|| (recipient, self.object_ref(id)))
            })
    }

    pub(super) fn destroy_event_equipment(&mut self, item: &SpellView) {
        let Some(event) = &item.event_object else {
            return;
        };
        let EventObjectFacts::AttachedEquipment(saved) = &event.facts else {
            return;
        };
        if !self.on_battlefield(event.object.card)
            || self.object_ref(event.object.card) != event.object
        {
            self.destroy_objects_outcome(saved.iter().copied());
            return;
        }
        let mut equipment: Vec<_> = self
            .live_equipment_links()
            .filter_map(|(recipient, equipment)| (recipient == event.object).then_some(equipment))
            .collect();
        equipment.sort_unstable();
        self.destroy_objects_outcome(equipment);
    }

    pub(super) fn attached_permanent(&self, item: &SpellView) -> Option<CardId> {
        let target = item.attachment_reference(&self.state.objects)?;
        (self.on_battlefield(target.card) && self.object_ref(target.card) == target)
            .then_some(target.card)
    }
    pub(super) fn attached_subject(&self, item: &SpellView) -> Option<CardId> {
        self.single_permanent_subject(item, crate::cards::Subject::Attached)
            .filter(|&id| self.is_creature(id))
    }

    pub(super) fn grow_attached_by_ability_resolutions(&mut self, item: &SpellView) {
        let (Some(source), StackKind::ActivatedAbility { ability }) = (item.source, item.kind)
        else {
            return;
        };
        let origin = item
            .self_granted_activation
            .as_deref()
            .map(|grant| grant.grant_timestamp)
            .or(item.source_ability_origin);
        let rows = self.state.counted_resolutions.get_or_insert_default();
        let count = if let Some(row) = rows.iter_mut().find(|row| {
            row.source == source.object
                && row.definition == source.card
                && row.ability == ability
                && row.origin == origin
                && row.borrowed_slot == item.borrowed_slot
        }) {
            row.count = row
                .count
                .checked_add(1)
                .capacity("ability resolution count exhausted");
            row.count
        } else {
            rows.push(AbilityResolutionCount {
                source: source.object,
                definition: source.card,
                ability,
                origin,
                borrowed_slot: item.borrowed_slot,
                count: 1,
            });
            1
        };
        if let Some(id) = self.attached_subject(item) {
            self.state.objects[id as usize].growth += Stats {
                power: i128::from(count),
                toughness: 0,
            };
        }
    }

    pub(super) fn keywords(&self, id: CardId) -> Keywords {
        self.characteristic_query().keywords(id)
    }

    pub(super) fn attached_to_controlled_creature(
        &self,
        object: ObjectRef,
        player: Player,
    ) -> bool {
        self.on_battlefield(object.card)
            && self.object_ref(object.card) == object
            && self.state.objects[object.card as usize]
                .attached_to
                .is_some_and(|recipient| {
                    self.on_battlefield(recipient.card)
                        && self.object_ref(recipient.card) == recipient
                        && self.state.objects[recipient.card as usize].controller == player
                        && self.is_creature(recipient.card)
                })
    }
    pub(super) fn equipment_attached_to_target(
        &self,
        item: &SpellView,
        group: u16,
        equipment: ObjectRef,
    ) -> bool {
        if !self.on_battlefield(equipment.card)
            || self.object_ref(equipment.card) != equipment
            || !ability_world::CharacteristicWorld::is_equipment(self, equipment.card)
        {
            return false;
        }
        let Some(recipient) = self.state.objects[equipment.card as usize].attached_to else {
            return false;
        };
        self.on_battlefield(recipient.card)
            && item.targets.iter().any(|bound| {
                bound.group == group
                    && bound.object == Some(recipient)
                    && self.same_target_object(*bound)
            })
    }

    pub(super) fn equipment_attached_to_target_group<'a>(
        &'a self,
        item: &'a SpellView,
        group: u16,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        item.targets
            .iter()
            .filter(move |bound| bound.group == group && self.same_target_object(**bound))
            .filter_map(|bound| bound.object)
            .flat_map(|recipient| self.source_equipment_refs(recipient))
    }
    pub(super) fn unattach_event_object(&mut self, item: &SpellView) {
        if let Some(event) = &item.event_object
            && self.unattach(event.object)
        {
            self.refresh_controllers();
        }
    }
    pub(super) fn unattach(&mut self, object: ObjectRef) -> bool {
        self.unattach_with_event(object, true)
    }

    pub(super) fn unattach_with_event(&mut self, object: ObjectRef, emit_event: bool) -> bool {
        if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
            return false;
        }
        let attachment = &self.state.objects[object.card as usize];
        if !attachment.is_attached() {
            return false;
        }
        if let Some(target) = attachment.attached_to {
            if emit_event {
                self.record_detachment(object, target);
            }
            self.remember_equipped_copy_before_detachment(object, target);
        }
        let attachment = &mut self.state.objects[object.card as usize];
        attachment.attached_to = None;
        attachment.attached_to_player = None;
        if let Some(roles) = &mut self.state.roles {
            returned_auras::end_bestow(roles, object);
        }
        self.forget_reconfigure_form(object);
        self.forget_control_attachment(object);
        self.forget_attachment_origin(object);
        self.renew_copy_grant_origin(object, false);
        self.prune_source_bound_copies();
        true
    }
    pub(super) fn equipment_can_attach(&self, source: ObjectRef, target: ObjectRef) -> bool {
        can_attach(self, source, target)
    }
    pub(super) fn attach_equipment(&mut self, source: ObjectRef, target: ObjectRef) -> bool {
        self.attach_equipment_with_event(source, target, true)
    }

    pub(super) fn equip_planeswalker(&mut self, source: ObjectRef, target: ObjectRef) -> bool {
        if !self.on_battlefield(source.card)
            || !can_attach_with_target_kinds(
                self,
                source,
                target,
                self.state.objects[source.card as usize].controller,
                64,
            )
        {
            return false;
        }
        self.commit_equipment_attachment(source, target, true);
        true
    }

    /// Entry event dispatch reports attachments already present on their entrants.
    pub(super) fn attach_equipment_with_event(
        &mut self,
        source: ObjectRef,
        target: ObjectRef,
        emit_event: bool,
    ) -> bool {
        if !self.equipment_can_attach(source, target) {
            return false;
        }
        self.commit_equipment_attachment(source, target, emit_event);
        true
    }

    fn forget_reconfigure_form(&mut self, source: ObjectRef) {
        if let Some(roles) = &mut self.state.roles {
            roles
                .animations
                .retain(|row| !(row.reconfigured && row.object == source));
        }
    }

    fn set_reconfigure_form(&mut self, source: ObjectRef, reconfigure: bool) {
        self.forget_reconfigure_form(source);
        if reconfigure {
            let timestamp = self.next_role_timestamp();
            self.state
                .roles
                .as_mut()
                .or_rollback("active roles")
                .animations
                .push(characteristic_layers::reconfigure_form(source, timestamp));
        }
    }

    fn commit_equipment_attachment(
        &mut self,
        source: ObjectRef,
        target: ObjectRef,
        emit_event: bool,
    ) {
        let previous = self.state.objects[source.card as usize].attached_to;
        if previous != Some(target) {
            if let Some(former) = previous {
                self.record_detachment(source, former);
            }
            let reconfigure = has_reconfigure(self, source.card) && self.is_creature(target.card);
            self.set_reconfigure_form(source, reconfigure);
            self.forget_control_attachment(source);
            self.forget_attachment_origin(source);
            self.retimestamp_live_static_source(source);
            self.retimestamp_hand_size_source(source);
            self.renew_copy_grant_origin(source, false);
            let object = &mut self.state.objects[source.card as usize];
            object.attached_to = Some(target);
            object.attached_to_player = None;
            self.prune_source_bound_copies();
            if emit_event {
                self.self_attachment_triggers(source, target);
            }
        }
    }

    fn record_detachment(&mut self, attachment: ObjectRef, former: ObjectRef) {
        if self.has_trigger(attachment.card, |ability| {
            ability.condition.event() == TriggerCondition::SelfBecomesUnattachedFromPermanent
        }) {
            let before = self.object_view(attachment.card);
            self.queue_self_detachment_triggers(&before, former);
        }
    }

    pub(super) fn queue_self_detachment_triggers(
        &mut self,
        source: &ObjectView,
        former: ObjectRef,
    ) {
        for (index, trigger) in source.trigger_templates() {
            if trigger.condition.event() == TriggerCondition::SelfBecomesUnattachedFromPermanent
                && self.queue_trigger(source, index)
            {
                self.state
                    .pending_trigger_mut()
                    .set_event_object(EventObjectView {
                        object: former,
                        facts: EventObjectFacts::Identity,
                        semantic_objects: None,
                        conniver_creature: None,
                        subtype_lki: None,
                    });
            }
        }
    }

    pub(super) fn queue_attachment_trigger(
        &mut self,
        observer: &ObjectView,
        index: usize,
        attachment: &ObjectView,
        recipient: ObjectRef,
    ) {
        let origin = self.ensure_attachment_origin(attachment.reference);
        let event = AttachmentTriggerView {
            grantor: attachment.reference,
            granting_card: attachment.card,
            recipient,
            defender: None,
            static_origin: None,
            granted: false,
            origin: Some(origin),
        };
        if self.queue_trigger_from(observer, index, Some(Box::new(event))) {
            self.state
                .pending_trigger_mut()
                .refer_objects([attachment.reference, recipient]);
        }
    }

    pub(super) fn ensure_attachment_origin(&mut self, source: ObjectRef) -> u64 {
        let roles = self.state.roles.get_or_insert_default();
        roles.attachment_origin(source).unwrap_or_else(|| {
            let origin = roles.next_acquisition();
            roles.attachment_origins.push((source, origin));
            origin
        })
    }

    pub(super) fn forget_attachment_origin(&mut self, source: ObjectRef) {
        if let Some(roles) = &mut self.state.roles {
            roles
                .attachment_origins
                .retain(|(object, _)| *object != source);
            if let Some(choices) = &mut roles.attachment_copy_recipes
                && let Ok(index) =
                    choices.binary_search_by_key(&source.card, |choice| choice.source.card)
                && choices[index].source == source
            {
                choices[index].suspended = None;
            }
        }
    }

    pub(super) fn exact_attachment_event_is_live(&self, event: &AttachmentTriggerView) -> bool {
        event.origin.is_some()
            && self.attachment_is_live(event.grantor, event.recipient)
            && self
                .state
                .roles
                .as_ref()
                .and_then(|roles| roles.attachment_origin(event.grantor))
                == event.origin
    }

    pub(super) fn self_attachment_triggers(&mut self, attachment: ObjectRef, recipient: ObjectRef) {
        let observes = |ability: &TriggeredAbility| {
            ability.condition.event() == TriggerCondition::SelfBecomesAttachedToCreature
        };
        if !self.has_trigger(attachment.card, observes)
            || !self.attachment_is_live(attachment, recipient)
            || !self.is_creature(recipient.card)
        {
            return;
        }
        let source = self.object_view(attachment.card);
        for (index, _) in source
            .trigger_templates()
            .filter(|(_, ability)| observes(ability))
        {
            self.queue_attachment_trigger(&source, index, &source, recipient);
        }
    }

    pub(super) fn new_source_attachment_pair(
        &self,
        item: &SpellView,
        group: u16,
    ) -> Option<(ObjectRef, ObjectRef)> {
        let source = item.source?.object;
        let recipient = item
            .targets
            .iter()
            .find(|bound| bound.group == group)
            .and_then(|bound| bound.object)?;
        (self.equipment_can_attach(source, recipient)
            && self.state.objects[source.card as usize].attached_to != Some(recipient))
        .then_some((source, recipient))
    }
    pub(super) fn complete_optional_source_attachment(&mut self, skip_to: usize) {
        let resolution = self.state.active_resolution();
        match resolution.program.get(resolution.pc.saturating_sub(1)) {
            Some(Instruction::MayAttachSource { recipient, .. }) => {
                let pair = self.new_source_attachment_pair(&resolution.item, *recipient);
                if !pair.is_some_and(|(source, recipient)| self.attach_equipment(source, recipient))
                {
                    self.state.active_resolution_mut().pc = skip_to;
                }
            }
            Some(Instruction::MayMoveAttachmentByGroups {
                attachment,
                recipient,
            }) => {
                if let Some((attachment, recipient)) =
                    self.attachment_move_pair(&resolution.item, *attachment, *recipient)
                {
                    if ability_world::CharacteristicWorld::is_aura(self, attachment.card) {
                        self.reattach_battlefield_aura(attachment, recipient);
                    } else {
                        self.attach_equipment(attachment, recipient);
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn attachment_move_pair(
        &self,
        item: &SpellView,
        attachment: u16,
        recipient: u16,
    ) -> Option<(ObjectRef, ObjectRef)> {
        let target = |group| {
            item.targets
                .iter()
                .find(|bound| bound.group == group && self.same_target_object(**bound))?
                .object
        };
        let source = target(attachment)?;
        let bearer = target(recipient)?;
        if source == bearer
            || !self.on_battlefield(source.card)
            || self.current_kinds(source.card) & crate::cards::BATTLE_KIND != 0
            || self.state.objects[source.card as usize].attached_to == Some(bearer)
        {
            return None;
        }
        let aura = ability_world::CharacteristicWorld::is_aura(self, source.card);
        let equipment = ability_world::CharacteristicWorld::is_equipment(self, source.card);
        ((aura || equipment)
            && (!aura
                || !self.is_creature(source.card)
                    && self.battlefield_aura_can_enchant(source.card, bearer))
            && (!equipment || self.equipment_can_attach(source, bearer)))
        .then_some((source, bearer))
    }

    pub(super) fn move_source_aura(&mut self, item: &SpellView) {
        let Some(source) = item.source.map(|source| source.object) else {
            return;
        };
        let Some(bearer) = item
            .targets
            .iter()
            .find(|target| self.same_target_object(**target))
            .and_then(|target| target.object)
        else {
            return;
        };
        self.move_exact_source_aura(source, bearer);
    }

    pub(super) fn move_exact_source_aura(&mut self, source: ObjectRef, bearer: ObjectRef) {
        if self.can_move_exact_source_aura(source, bearer) {
            self.reattach_battlefield_aura(source, bearer);
        }
    }

    pub(super) fn can_move_exact_source_aura(&self, source: ObjectRef, bearer: ObjectRef) -> bool {
        source != bearer
            && self.on_battlefield(source.card)
            && self.object_ref(source.card) == source
            && ability_world::CharacteristicWorld::is_aura(self, source.card)
            && !self.is_creature(source.card)
            && self.current_kinds(source.card) & crate::cards::BATTLE_KIND == 0
            && self.state.objects[source.card as usize].attached_to != Some(bearer)
            && self.battlefield_aura_can_enchant(source.card, bearer)
            && (!ability_world::CharacteristicWorld::is_equipment(self, source.card)
                || self.equipment_can_attach(source, bearer))
    }

    pub(super) fn reattach_battlefield_aura(&mut self, source: ObjectRef, recipient: ObjectRef) {
        let watch = self.freeze_control_watch();
        self.forget_control_attachment(source);
        self.forget_attachment_origin(source);
        let aura = &mut self.state.objects[source.card as usize];
        aura.attached_to = Some(recipient);
        aura.attached_to_player = None;
        self.retimestamp_live_static_source(source);
        self.retimestamp_hand_size_source(source);
        if self.state.objects[source.card as usize]
            .card
            .role()
            .is_some()
        {
            let timestamp = self.static_source_timestamp(source);
            self.record_role(source, recipient, timestamp);
        }
        self.renew_copy_grant_origin(source, false);
        self.prune_source_bound_copies();
        self.apply_chosen_attachment_copy(source);
        self.refresh_controllers_after(Some(watch));
        self.self_attachment_triggers(source, recipient);
        let aura = self.object_view(source.card);
        let observers: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                object.zone == Zone::Battlefield
                    && object.controller == aura.controller
                    && self.has_trigger(*id as CardId, |ability| {
                        matches!(
                            ability.condition.event(),
                            TriggerCondition::ControlledAuraAttachesToOpponentNonland
                                | TriggerCondition::ControlledAuraAttachesToControlledCreature
                        )
                    })
            })
            .map(|(id, _)| self.object_view(id as CardId))
            .collect();
        self.aura_attachment_triggers(&aura, recipient, &observers);
    }
    pub(super) fn attach_reflexive_subjects(&mut self, item: &SpellView) -> bool {
        let Some(recipient) = item
            .targets
            .iter()
            .find(|b| b.group == 0 && self.same_target_object(**b))
            .and_then(|b| b.object)
        else {
            return false;
        };
        let Some(subject) = item.reflexive_subject.as_ref() else {
            return false;
        };
        let equipment: Vec<_> = std::iter::once(subject.object)
            .chain(subject.additional_objects.iter().copied())
            .filter(|&source| {
                self.equipment_can_attach(source, recipient)
                    && self.state.objects[source.card as usize].attached_to != Some(recipient)
            })
            .collect();
        self.order_equipment_attachments(item, recipient, equipment)
    }
    pub(super) fn entering_equipment_attachment(
        &self,
        item: &SpellView,
    ) -> Option<(ObjectRef, ObjectRef)> {
        let equipment = item.entering_object?;
        let target = item
            .targets
            .iter()
            .find(|bound| self.same_target_object(**bound))?
            .object?;
        (self.equipment_can_attach(equipment, target)
            && self.state.objects[equipment.card as usize].attached_to != Some(target))
        .then_some((equipment, target))
    }

    pub(super) fn event_equipment_for_source(
        &self,
        item: &SpellView,
    ) -> Option<(ObjectRef, Vec<ObjectRef>)> {
        let recipient = item.source()?.object;
        let event = item.event_object.as_ref()?;
        let EventObjectFacts::AttachedEquipment(saved) = &event.facts else {
            return None;
        };
        if !self.on_battlefield(recipient.card) || self.object_ref(recipient.card) != recipient {
            return None;
        }
        let mut equipment = if self.on_battlefield(event.object.card)
            && self.object_ref(event.object.card) == event.object
        {
            self.source_equipment_refs(event.object).collect()
        } else {
            saved.clone()
        };
        equipment.retain(|&object| {
            self.equipment_can_attach(object, recipient)
                && self.state.objects[object.card as usize].attached_to != Some(recipient)
        });
        (!equipment.is_empty()).then_some((recipient, equipment))
    }

    pub(super) fn attach_selected_equipment_to_attached(
        &mut self,
        item: &SpellView,
        group: u16,
    ) -> bool {
        let Some(recipient) = self.attached_subject(item).map(|id| self.object_ref(id)) else {
            return false;
        };
        // Freeze the exact legal objects before their controllers choose
        // relative timestamps during resolution (CR 613.7m).
        let equipment: Vec<_> = item
            .targets
            .iter()
            .filter(|b| b.group == group)
            .filter_map(|b| b.object)
            .filter(|&r| self.equipment_can_attach(r, recipient))
            .filter(|r| self.state.objects[r.card as usize].attached_to != Some(recipient))
            .collect();
        self.order_equipment_attachments(item, recipient, equipment)
    }
    pub(super) fn attach_groups_reflexive(
        &mut self,
        item: &SpellView,
        equipment: u16,
        recipient: u16,
        ability: u16,
    ) -> bool {
        let Some(recipient) = item
            .targets
            .iter()
            .find(|b| b.group == recipient && self.same_target_object(**b))
            .and_then(|b| b.object)
        else {
            return false;
        };
        let equipment = item
            .targets
            .iter()
            .filter(|b| b.group == equipment && self.same_target_object(**b))
            .filter_map(|b| b.object)
            .filter(|&r| self.equipment_can_attach(r, recipient))
            .filter(|r| self.state.objects[r.card as usize].attached_to != Some(recipient))
            .collect();
        self.order_equipment_attachments_reflexive(item, recipient, equipment, Some(ability))
    }
    #[cfg(feature = "test-support")]
    pub(super) fn attach_equipment_batch(
        &mut self,
        equipment: &[ObjectRef],
        recipient: ObjectRef,
    ) -> usize {
        self.attach_equipment_batch_objects(equipment, recipient)
            .len()
    }
    pub(super) fn attach_equipment_batch_objects(
        &mut self,
        equipment: &[ObjectRef],
        recipient: ObjectRef,
    ) -> Vec<ObjectRef> {
        self.attach_equipment_assignments(equipment.iter().map(|&source| (source, recipient)))
    }

    pub(super) fn attach_equipment_assignments(
        &mut self,
        assignments: impl IntoIterator<Item = (ObjectRef, ObjectRef)>,
    ) -> Vec<ObjectRef> {
        // Recheck the complete final set before any attachment changes. No
        // partial batch is exposed while choosing relative timestamps.
        let assignments: Vec<_> = assignments
            .into_iter()
            .filter(|&(source, recipient)| {
                self.equipment_can_attach(source, recipient)
                    && self.state.objects[source.card as usize].attached_to != Some(recipient)
            })
            .map(|(source, recipient)| (source, recipient, has_reconfigure(self, source.card)))
            .collect();
        for &(source, recipient, reconfigure) in &assignments {
            self.set_reconfigure_form(source, reconfigure);
            self.forget_control_attachment(source);
            self.forget_attachment_origin(source);
            self.state.objects[source.card as usize].attached_to = Some(recipient);
        }
        for &(source, _, _) in &assignments {
            self.retimestamp_live_static_source(source);
            self.retimestamp_hand_size_source(source);
            self.renew_copy_grant_origin(source, false);
        }
        self.prune_source_bound_copies();
        for &(source, recipient, _) in &assignments {
            self.self_attachment_triggers(source, recipient);
        }
        assignments
            .into_iter()
            .map(|(source, _, _)| source)
            .collect()
    }
}

/// An Aura can leave with the trigger pending. Only its first link may use
/// last-known information. The Equipment and its bearer must still be live.
pub(super) fn enchanted_equipment_bearer<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    enchanted: Option<ObjectRef>,
) -> Option<ObjectRef> {
    let equipment = enchanted?;
    let bearer = world.object(equipment.card).attached_to?;
    (world.attachment_link(equipment, bearer)
        && world.is_equipment(equipment.card)
        && world.kinds(bearer.card) & crate::cards::CREATURE_KIND != 0)
        .then_some(bearer)
}

pub(super) fn attached_to_creature<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> bool {
    world.object(id).attached_to.is_some_and(|host| {
        world.attachment_link(world.reference(id), host) && world.kinds(host.card) & 1 != 0
    })
}

pub(super) fn has_reconfigure<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> bool {
    let printed = world.definition(id);
    if printed
        .activations()
        .iter()
        .any(|ability| ability.program == [Instruction::ReconfigureAttach])
        && world.printed_abilities_available(id)
    {
        return true;
    }
    borrowed_activations::abilities(world, id)
        .into_iter()
        .any(|ability| {
            ability
                .definition
                .activations()
                .get(usize::from(ability.ability))
                .is_some_and(|rules| rules.program == [Instruction::ReconfigureAttach])
        })
}

/// Effect attachment has no equip activation or controller restriction.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn can_attach<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    target: ObjectRef,
) -> bool {
    world.object(source.card).zone == Zone::Battlefield
        && can_attach_as(world, source, target, world.object(source.card).controller)
}

/// An exact existing or prospective Equipment controlled by this player.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn can_attach_as<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    target: ObjectRef,
    controller: Player,
) -> bool {
    can_attach_with_target_kinds(world, source, target, controller, 1)
}

fn can_attach_with_target_kinds<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    target: ObjectRef,
    controller: Player,
    target_kinds: u16,
) -> bool {
    source != target
        && world.reference(source.card) == source
        && world.is_equipment(source.card)
        && world.kinds(source.card) & crate::cards::BATTLE_KIND == 0
        && (world.kinds(source.card) & 1 == 0 || has_reconfigure(world, source.card))
        && world.object(target.card).zone == Zone::Battlefield
        && world.reference(target.card) == target
        && world.kinds(target.card) & target_kinds != 0
        && equipment_recipient_toughness_legal(world, source.card, target.card)
        && !characteristic_query::CharacteristicQuery::in_world(world)
            .keywords(target.card)
            .protects_from_controller(
                world.colors(source.card),
                world.kinds(source.card),
                controller != world.object(target.card).controller,
                || world.mana_value(source.card) % 2 == 1,
            )
        && world
            .protection_exception(target.card)
            .is_none_or(|allowed| allowed == world.mana_value(source.card))
        && !world
            .protections_from_source(
                target.card,
                || {
                    Some((
                        world.colors(source.card),
                        world.kinds(source.card),
                        controller,
                    ))
                },
                |subtype| {
                    world
                        .subtypes(source.card)
                        .has(world.definition(source.card), subtype)
                },
            )
            .any()
}

fn equipment_recipient_toughness_legal<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    source: CardId,
    target: CardId,
) -> bool {
    let query = std::cell::OnceCell::new();
    world.definition(source).static_fragments().all(|fragment| {
        let StaticAbilityFragment::EquipmentRecipientToughnessAtLeast(minimum) = *fragment else {
            return true;
        };
        let query =
            query.get_or_init(|| characteristic_query::CharacteristicQuery::in_world(world));
        !query.continuous_fragment_available(source, |candidate| std::ptr::eq(candidate, fragment))
            || query.stats(target).toughness >= i128::from(minimum)
    })
}
