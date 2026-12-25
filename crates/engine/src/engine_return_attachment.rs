//! Exact successful return results and public, nontargeting Equipment choices.
use super::*;
use std::collections::{BTreeMap, VecDeque};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) enum ControlledEquipmentSelection {
    One(Option<&'static str>),
    Any,
    UntilNextEndStep(u16),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AttachmentCallback {
    Reflexive(u16),
    UnattachAtNextEndStep(u16),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ReturnAttachment {
    pub origin: ObjectRef,
    pub player: Player,
    pub recipient: Option<ObjectRef>,
    pub entering: bool,
    order: Option<Box<EquipmentOrder>>,
    callback: Option<AttachmentCallback>,
    exact_equipment: Option<Box<[ObjectRef]>>,
    required: bool,
    selected: Option<legality_work::Rows<ObjectRef>>,
    pairing: Option<Box<EquipmentPairing>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct EquipmentPairing {
    remaining: VecDeque<ObjectRef>,
    available: legality_work::Rows<ObjectRef>,
    /// Map each chosen Equipment to one exact entrant for simultaneous attachment.
    assigned: BTreeMap<ObjectRef, ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct EquipmentOrder {
    remaining: [legality_work::Rows<ObjectRef>; 2],
    chosen: legality_work::Rows<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ReturnAttachment {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.exact_equipment.as_ref().map_or(0, |equipment| {
                equipment.len() * std::mem::size_of::<ObjectRef>()
            })
            + self.selected.as_ref().map_or(0, |equipment| {
                equipment.len() * std::mem::size_of::<ObjectRef>()
            })
            + self.order.as_ref().map_or(0, |order| {
                std::mem::size_of::<EquipmentOrder>()
                    + (order
                        .remaining
                        .iter()
                        .map(legality_work::Rows::len)
                        .sum::<usize>()
                        + order.chosen.len())
                        * std::mem::size_of::<ObjectRef>()
            })
            + self.pairing.as_ref().map_or(0, |pairs| {
                std::mem::size_of::<EquipmentPairing>()
                    + (pairs.remaining.len() + pairs.available.len() + 2 * pairs.assigned.len())
                        * std::mem::size_of::<ObjectRef>()
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct EquipmentAttachmentView {
    pub player: Player,
    pub recipient: ObjectView,
    pub candidates: Vec<ObjectRef>,
    /// Whether the effect requires selecting one legal Equipment.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    /// The current public selection when the effect allows any number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<Vec<ObjectRef>>,
    /// Mandatory relative timestamp choice for an already selected batch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordering: Option<bool>,
    /// The public prefix of the simultaneous attachment timestamps.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub prior_public_order: Vec<ObjectRef>,
    /// Equipment and their selected recipients before a simultaneous assignment is committed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignments: Option<Vec<(ObjectRef, ObjectRef)>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn exact_graveyard_attachment(
        &self,
        attachment: ObjectRef,
        controller: Player,
    ) -> Option<(Card, bool)> {
        let object = self.state.objects.get(attachment.card as usize)?;
        if object.zone != Zone::Graveyard
            || object.owner != controller
            || self.object_ref(attachment.card) != attachment
        {
            return None;
        }
        let aura = self.has_subtype(attachment.card, "Aura");
        (aura || self.has_subtype(attachment.card, "Equipment")).then_some((object.card, aura))
    }

    pub(super) fn return_target_attachment(&mut self, item: &SpellView) -> bool {
        let Some(attachment) = item
            .targets
            .iter()
            .find(|bound| self.same_target_object(**bound))
            .and_then(|bound| bound.object)
            .filter(|&object| {
                self.exact_graveyard_attachment(object, item.controller)
                    .is_some()
            })
        else {
            return false;
        };
        self.start_effect_choice(
            item,
            EffectChoiceKind::ReturnAttachmentRecipient { attachment },
            PlayerSet::Controller,
            evidence::cost(0).filter,
            1,
            None,
        )
    }

    pub(super) fn returned_attachment_recipient(
        &self,
        attachment: ObjectRef,
        recipient: ObjectRef,
        controller: Player,
    ) -> bool {
        let Some((card, aura)) = self.exact_graveyard_attachment(attachment, controller) else {
            return false;
        };
        if !self.on_battlefield(recipient.card)
            || self.object_ref(recipient.card) != recipient
            || self.state.objects[recipient.card as usize].controller != controller
            || !self.is_creature(recipient.card)
        {
            return false;
        }
        if aura {
            ability_world::aura_can_enchant(
                self,
                card,
                controller,
                card.colors(),
                || self.granted_subtypes(attachment.card),
                recipient,
            )
        } else {
            equipment::can_attach_as(self, attachment, recipient, controller)
        }
    }

    pub(super) fn finish_returned_attachment(
        &mut self,
        attachment: ObjectRef,
        recipient: Option<ObjectRef>,
        controller: Player,
    ) {
        let Some((_, aura)) = self.exact_graveyard_attachment(attachment, controller) else {
            return;
        };
        let recipient = recipient
            .filter(|&target| self.returned_attachment_recipient(attachment, target, controller));
        if recipient.is_none() && aura {
            return;
        }
        let mut movement = self.entry_move(attachment.card, Zone::Battlefield, false);
        movement.controller = controller;
        movement.attachment = recipient;
        self.stage_entries(vec![movement], None);
    }

    pub(super) fn may_attach_controlled_equipment(
        &mut self,
        item: &SpellView,
        group: u16,
        selection: ControlledEquipmentSelection,
    ) -> bool {
        let recipient = item
            .targets
            .iter()
            .find(|b| b.group == group && self.same_target_object(**b))
            .and_then(|b| b.object)
            .filter(|r| {
                self.on_battlefield(r.card)
                    && self.is_creature(r.card)
                    && match selection {
                        ControlledEquipmentSelection::One(Some(subtype)) => {
                            self.has_subtype(r.card, subtype)
                        }
                        _ => true,
                    }
            });
        let Some(recipient) = recipient else {
            return false;
        };
        self.start_controlled_equipment_selection(item, recipient, selection)
    }
    pub(super) fn start_controlled_equipment_selection(
        &mut self,
        item: &SpellView,
        recipient: ObjectRef,
        selection: ControlledEquipmentSelection,
    ) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        self.state.active_resolution_mut().return_attachment = Some(Box::new(ReturnAttachment {
            origin: source.object,
            player: item.controller,
            recipient: Some(recipient),
            entering: false,
            order: None,
            callback: match selection {
                ControlledEquipmentSelection::UntilNextEndStep(ability) => {
                    Some(AttachmentCallback::UnattachAtNextEndStep(ability))
                }
                _ => None,
            },
            exact_equipment: None,
            required: false,
            selected: matches!(selection, ControlledEquipmentSelection::Any).then(Default::default),
            pairing: None,
        }));
        self.advance_return_attachment()
    }
    pub(super) fn attach_prior_source_equipment(&mut self, item: &SpellView, group: u16) -> bool {
        let Some(source) = item.source.map(|source| source.object) else {
            return false;
        };
        let Some(recipient) = item
            .targets
            .iter()
            .find(|bound| bound.group == group && self.same_target_object(**bound))
            .and_then(|bound| bound.object)
        else {
            return false;
        };
        let mut equipment: Vec<_> =
            if self.on_battlefield(source.card) && self.object_ref(source.card) == source {
                self.source_equipment_refs(source).collect()
            } else {
                item.source_quantity_lki
                    .as_ref()
                    .and_then(|facts| facts.attached_equipment.as_deref())
                    .unwrap_or(&[])
                    .to_vec()
            };
        equipment.retain(|&equipment| self.equipment_can_attach(equipment, recipient));
        self.choose_exact_equipment(item, recipient, equipment, true)
    }

    pub(super) fn reflexive_equipment_for<'a>(
        &'a self,
        item: &'a SpellView,
        recipient: ObjectRef,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        item.reflexive_subject
            .iter()
            .flat_map(|subject| {
                std::iter::once(subject.object).chain(subject.additional_objects.iter().copied())
            })
            .filter(move |&equipment| self.equipment_can_attach(equipment, recipient))
    }

    pub(super) fn choose_reflexive_equipment(
        &mut self,
        item: &SpellView,
        recipient: ObjectRef,
    ) -> bool {
        let equipment = self.reflexive_equipment_for(item, recipient).collect();
        self.choose_exact_equipment(item, recipient, equipment, false)
    }

    fn choose_exact_equipment(
        &mut self,
        item: &SpellView,
        recipient: ObjectRef,
        equipment: Vec<ObjectRef>,
        required: bool,
    ) -> bool {
        match equipment.as_slice() {
            [] => return false,
            [only] => {
                self.attach_equipment(*only, recipient);
                return false;
            }
            _ => (),
        }
        let Some(source) = item.source else {
            return false;
        };
        self.state.active_resolution_mut().return_attachment = Some(Box::new(ReturnAttachment {
            origin: source.object,
            player: item.controller,
            recipient: Some(recipient),
            entering: false,
            order: None,
            callback: None,
            exact_equipment: Some(equipment.into_boxed_slice()),
            required,
            selected: None,
            pairing: None,
        }));
        self.advance_return_attachment()
    }
    pub(super) fn order_equipment_attachments(
        &mut self,
        item: &SpellView,
        recipient: ObjectRef,
        equipment: Vec<ObjectRef>,
    ) -> bool {
        self.order_equipment_attachments_reflexive(item, recipient, equipment, None)
    }
    pub(super) fn order_equipment_attachments_reflexive(
        &mut self,
        item: &SpellView,
        recipient: ObjectRef,
        equipment: Vec<ObjectRef>,
        reflexive: Option<u16>,
    ) -> bool {
        if equipment.len() < 2 {
            let attached = self.attach_equipment_batch_objects(&equipment, recipient);
            if !attached.is_empty()
                && let Some(ability) = reflexive
            {
                self.queue_reflexive_objects(
                    item,
                    ability,
                    std::iter::once(recipient).chain(attached),
                );
            }
            return false;
        }
        let Some(source) = item.source else {
            return false;
        };
        let mut remaining = [Vec::new(), Vec::new()];
        for reference in equipment {
            let controller = self.state.objects[reference.card as usize].controller;
            remaining[controller.index()].push(reference);
        }
        for candidates in &mut remaining {
            candidates.sort_unstable();
        }
        self.state.active_resolution_mut().return_attachment = Some(Box::new(ReturnAttachment {
            origin: source.object,
            player: item.controller,
            recipient: Some(recipient),
            entering: false,
            callback: reflexive.map(AttachmentCallback::Reflexive),
            exact_equipment: None,
            required: false,
            selected: None,
            pairing: None,
            order: Some(Box::new(EquipmentOrder {
                remaining: remaining.map(Into::into),
                chosen: Default::default(),
            })),
        }));
        self.advance_return_attachment()
    }
    pub(super) fn return_source_with_equipment(&mut self, item: &SpellView, counter: CounterKind) {
        let Some(source) = item.source else {
            return;
        };
        if self.object_ref(source.id) != source.object
            || self.state.objects[source.id as usize].zone != Zone::Graveyard
        {
            return;
        }
        self.state.active_resolution_mut().return_attachment = Some(Box::new(ReturnAttachment {
            origin: source.object,
            player: item.controller,
            recipient: None,
            entering: true,
            order: None,
            callback: None,
            exact_equipment: None,
            required: false,
            selected: None,
            pairing: None,
        }));
        let mut movement = self.entry_move(source.id, Zone::Battlefield, false);
        movement.controller = item.controller;
        movement.effect_counter = Some((counter, 1));
        movement.equipment_after = true;
        self.stage_entries(vec![movement], None);
    }
    pub(super) fn capture_return_attachment_entry(
        &mut self,
        origin: ObjectRef,
        events: &[ZoneChange],
    ) {
        let Some(frame) = self
            .state
            .resolving
            .as_mut()
            .and_then(|r| r.return_attachment.as_mut())
        else {
            return;
        };
        if frame.entering && frame.origin == origin {
            frame.entering = false;
            frame.recipient = events
                .iter()
                .find(|event| {
                    event.before.reference == origin
                        && event.moved
                        && event.destination == Zone::Battlefield
                })
                .map(|event| event.after);
        }
    }
    fn visit_attachment_candidates(
        &self,
        frame: &ReturnAttachment,
        proposed: Option<&Action>,
        mut emit: impl FnMut(ObjectRef) -> bool,
    ) -> bool {
        let Some(recipient) = frame.recipient else {
            return false;
        };
        if !self.on_battlefield(recipient.card)
            || self.object_ref(recipient.card) != recipient
            || !self.is_creature(recipient.card)
        {
            return false;
        }
        let eligible = |equipment| {
            proposed.is_none_or(|a|matches!(a,Action::ChooseEquipmentAttachment{equipment:Some(wanted)} if *wanted==equipment)) && self.equipment_can_attach(equipment,recipient)
        };
        if let Some(equipment) = frame.exact_equipment.as_deref() {
            return equipment
                .iter()
                .copied()
                .any(|equipment| eligible(equipment) && emit(equipment));
        }
        if let Some(pairs) = &frame.pairing {
            return pairs
                .available
                .iter()
                .copied()
                .any(|equipment| eligible(equipment) && emit(equipment));
        }
        let selected = frame.selected.as_ref().map(|v| linear::IdSet::objects(v));
        self.state.objects.iter().enumerate().any(|(id, object)| {
            let equipment = self.object_ref(id as CardId);
            object.controller == frame.player
                && (!matches!(
                    frame.callback,
                    Some(AttachmentCallback::UnattachAtNextEndStep(_))
                ) || object.attached_to != Some(recipient))
                && selected
                    .as_ref()
                    .is_none_or(|ids| !ids.contains(linear::identity(Some(equipment))))
                && eligible(equipment)
                && emit(equipment)
        })
    }

    pub(super) fn advance_return_attachment(&mut self) -> bool {
        let Some(frame) = self
            .state
            .resolving
            .as_ref()
            .and_then(|r| r.return_attachment.as_ref())
        else {
            return false;
        };
        if frame.entering {
            return true;
        }
        if frame.order.is_some() {
            return self.advance_equipment_order();
        }
        if frame.pairing.is_some() {
            return self.advance_entrant_equipment_choices();
        }
        if frame
            .selected
            .as_ref()
            .is_some_and(|selected| !selected.is_empty())
            || self.visit_attachment_candidates(frame, None, |_| true)
        {
            self.state.pending = Pending::EquipmentAttachment {
                player: frame.player,
            };
            return true;
        }
        self.state.active_resolution_mut().return_attachment = None;
        false
    }
    fn advance_equipment_order(&mut self) -> bool {
        let resolution = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution");
        let order = resolution
            .return_attachment
            .as_mut()
            .or_rollback("return attachment")
            .order
            .as_mut()
            .or_rollback("order");
        // CR 613.7m: each controller orders their own attachments, in APNAP order.
        for player in [self.state.active, self.state.active.other()] {
            let remaining = &mut order.remaining[player.index()];
            if remaining.len() > 1 {
                self.state.pending = Pending::EquipmentAttachment { player };
                return true;
            }
            order.chosen.append(remaining);
        }
        let frame = resolution
            .return_attachment
            .take()
            .or_rollback("return attachment");
        let recipient = frame.recipient.or_rollback("recipient");
        let chosen = frame.order.or_rollback("order").chosen;
        if let Some(pairs) = frame.pairing {
            self.attach_equipment_assignments(
                chosen
                    .into_iter()
                    .map(|equipment| (equipment, pairs.assigned[&equipment])),
            );
            return false;
        }
        let attached = self.attach_equipment_batch_objects(&chosen, recipient);
        if !attached.is_empty()
            && let Some(AttachmentCallback::Reflexive(ability)) = frame.callback
        {
            let item = self.state.active_resolution().item.clone();
            self.queue_reflexive_objects(
                &item,
                ability,
                std::iter::once(recipient).chain(attached),
            );
        }
        false
    }
    pub(super) fn visit_return_attachment_actions(
        &self,
        player: Player,
        proposed: Option<&Action>,
        mut emit: impl FnMut(Action) -> bool,
    ) -> bool {
        let frame = match match self.state.resolving.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .return_attachment
        .as_ref()
        {
            Some(value) => value,
            None => return false,
        };
        if let Some(order) = &frame.order {
            return order.remaining[player.index()].iter().any(|&equipment| {
                emit(Action::ChooseEquipmentAttachment {
                    equipment: Some(equipment),
                })
            });
        }
        if !frame.required && emit(Action::ChooseEquipmentAttachment { equipment: None }) {
            return true;
        }
        self.visit_attachment_candidates(frame, proposed, |equipment| {
            emit(Action::ChooseEquipmentAttachment {
                equipment: Some(equipment),
            })
        })
    }
    pub(super) fn choose_equipment_attachment(
        &mut self,
        player: Player,
        equipment: Option<ObjectRef>,
    ) {
        let resolution = self.state.active_resolution_mut();
        let frame = resolution
            .return_attachment
            .as_mut()
            .or_rollback("return attachment");
        if let Some(order) = &mut frame.order {
            let equipment = equipment.or_rollback("mandatory timestamp ordering");
            let remaining = &mut order.remaining[player.index()];
            remaining.retain(|r| *r != equipment);
            order.chosen.push(equipment);
            if remaining.len() <= 1 {
                self.run_program();
            }
            return;
        }
        if let Some(pairs) = &mut frame.pairing {
            let recipient = frame
                .recipient
                .take()
                .or_rollback("current entrant for attachment choice");
            if let Some(equipment) = equipment {
                pairs.available.retain(|&remaining| remaining != equipment);
                pairs.assigned.insert(equipment, recipient);
            }
            self.run_program();
            return;
        }
        if let (Some(selected), Some(equipment)) = (&mut frame.selected, equipment) {
            selected.push(equipment);
            return;
        }
        let frame = resolution
            .return_attachment
            .take()
            .or_rollback("return attachment");
        if let Some(recipient) = frame.recipient {
            if let Some(mut selected) = frame.selected {
                // Reattaching to the same creature changes neither attachment nor timestamp.
                selected.retain(|&equipment| {
                    self.equipment_can_attach(equipment, recipient)
                        && self.state.objects[equipment.card as usize].attached_to
                            != Some(recipient)
                });
                let item = self.state.active_resolution().item.clone();
                if self.order_equipment_attachments(&item, recipient, selected.into()) {
                    return;
                }
            } else if let Some(equipment) = equipment
                && self.attach_equipment(equipment, recipient)
                && let Some(AttachmentCallback::UnattachAtNextEndStep(ability)) = frame.callback
            {
                let item = self.state.active_resolution().item.clone();
                self.schedule_delayed_step(
                    &item,
                    TriggerStep::End,
                    CastRelation::Any,
                    ability,
                    Some(equipment),
                    None,
                );
            }
        }
        self.run_program();
    }
    pub(super) fn equipment_attachment_view(
        &self,
        rows: &[Action],
    ) -> Option<EquipmentAttachmentView> {
        let Pending::EquipmentAttachment { player } = self.state.pending else {
            return None;
        };
        let frame = self.state.resolving.as_ref()?.return_attachment.as_ref()?;
        let recipient = frame.recipient?;
        let candidates = Self::listed_objects(rows);
        let prior_public_order = frame
            .order
            .as_ref()
            .map_or_else(Vec::new, |order| order.chosen.to_vec());
        Some(EquipmentAttachmentView {
            player,
            recipient: self.object_view(recipient.card),
            ordering: frame.order.as_ref().map(|_| true),
            candidates,
            required: frame.required,
            selected: frame.selected.as_ref().map(|rows| rows.to_vec()),
            prior_public_order,
            assignments: frame.pairing.as_ref().map(|pairs| {
                pairs
                    .assigned
                    .iter()
                    .map(|(&equipment, &bearer)| (equipment, bearer))
                    .collect()
            }),
        })
    }

    pub(super) fn remembered_equipment_recipient(
        &self,
        player: Player,
        recipient: ObjectRef,
    ) -> bool {
        self.state
            .resolving
            .as_ref()
            .and_then(|resolution| resolution.remembered_objects.as_ref())
            .is_some_and(|entrants| entrants.contains(&recipient))
            && self.on_battlefield(recipient.card)
            && self.object_ref(recipient.card) == recipient
            && self.is_creature(recipient.card)
            && self
                .state
                .objects
                .iter()
                .enumerate()
                .any(|(id, equipment)| {
                    equipment.controller == player
                        && self.equipment_can_attach(self.object_ref(id as CardId), recipient)
                })
    }

    pub(super) fn start_single_entrant_equipment_choice(&mut self, item: &SpellView) -> bool {
        let Some(entrants) = &self.state.active_resolution().remembered_objects else {
            return false;
        };
        let mut eligible = entrants
            .iter()
            .copied()
            .filter(|&recipient| self.remembered_equipment_recipient(item.controller, recipient));
        let Some(first) = eligible.next() else {
            return false;
        };
        if eligible.next().is_none() {
            return self.start_controlled_equipment_selection(
                item,
                first,
                ControlledEquipmentSelection::One(None),
            );
        }
        self.start_effect_choice(
            item,
            EffectChoiceKind::RememberedEquipmentRecipient,
            PlayerSet::Controller,
            evidence::cost(0).filter,
            1,
            Some(0),
        )
    }

    pub(super) fn start_entrant_equipment_choices(&mut self, item: &SpellView) -> bool {
        let Some(origin) = item.source.map(|source| source.object) else {
            return false;
        };
        let Some(entrants) = &self.state.active_resolution().remembered_objects else {
            return false;
        };
        let available: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && object.controller == item.controller
                    && ability_world::CharacteristicWorld::is_equipment(self, id))
                .then(|| self.object_ref(id))
            })
            .collect();
        if available.is_empty() {
            return false;
        }
        let remaining = entrants.iter().copied().collect();
        let resolution = self.state.active_resolution_mut();
        resolution.return_attachment = Some(Box::new(ReturnAttachment {
            origin,
            player: item.controller,
            recipient: None,
            entering: false,
            order: None,
            callback: None,
            exact_equipment: None,
            required: false,
            selected: None,
            pairing: Some(Box::new(EquipmentPairing {
                remaining,
                available: available.into(),
                assigned: BTreeMap::new(),
            })),
        }));
        self.advance_entrant_equipment_choices()
    }

    fn advance_entrant_equipment_choices(&mut self) -> bool {
        let mut frame = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .return_attachment
            .take()
            .or_rollback("return attachment");
        while !frame
            .pairing
            .as_ref()
            .or_rollback("pairing")
            .available
            .is_empty()
        {
            if frame.recipient.is_none() {
                frame.recipient = frame
                    .pairing
                    .as_mut()
                    .or_rollback("pairing")
                    .remaining
                    .pop_front();
            }
            if frame.recipient.is_none() {
                break;
            }
            if self.visit_attachment_candidates(&frame, None, |_| true) {
                self.state.pending = Pending::EquipmentAttachment {
                    player: frame.player,
                };
                self.state.active_resolution_mut().return_attachment = Some(frame);
                return true;
            }
            frame.recipient = None;
        }
        let pairs = &frame.pairing.as_ref().or_rollback("pairing").assigned;
        if pairs.len() < 2 {
            self.attach_equipment_assignments(
                pairs
                    .iter()
                    .map(|(&equipment, &target)| (equipment, target)),
            );
            return false;
        }
        // This effect selects only Equipment controlled by the resolving player, so
        // that player orders all of their timestamps even on an opponent's turn.
        let mut remaining = [Vec::new(), Vec::new()];
        remaining[frame.player.index()] = pairs.keys().copied().collect();
        frame.recipient = pairs.values().next().copied();
        frame.order = Some(Box::new(EquipmentOrder {
            remaining: remaining.map(Into::into),
            chosen: Default::default(),
        }));
        self.state.active_resolution_mut().return_attachment = Some(frame);
        self.advance_equipment_order()
    }
}
