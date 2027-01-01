//! Layer-two control effects. The object controller is a derived cache; baselines
//! and resolution-created effects remain owned independently of their sources.
use super::*;
use crate::cards::{DelayedTargetEvent, StaticAbilityFragment};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ControlBase {
    pub object: ObjectRef,
    pub controller: Player,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ControlEffect {
    pub object: ObjectRef,
    pub controller: Player,
    pub timestamp: u64,
    pub expires_turn: Option<u32>,
    pub expires_after_next_turn: Option<NextTurnControlExpiry>,
    pub attachment: Option<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ControlState {
    pub bases: legality_work::Rows<ControlBase>,
    pub effects: legality_work::Rows<ControlEffect>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
struct AppliedControl {
    object: ObjectRef,
    controller: Player,
    source: Option<ObjectRef>,
    /// Fixed control only while the captured player controls this exact source.
    source_condition: Option<(ObjectRef, Player)>,
    timestamp: u64,
}
/// The abilities and attachment facts that existed just before a layer-two event.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ControlWatch {
    sources: legality_work::Rows<ObjectView>,
    attached: legality_work::Rows<(ObjectRef, Player)>,
}
impl ControlWatch {
    pub(super) fn owned_bytes(&self) -> usize {
        self.sources.len() * std::mem::size_of::<ObjectView>()
            + self
                .sources
                .iter()
                .map(ObjectView::owned_bytes)
                .sum::<usize>()
            + self.attached.len() * std::mem::size_of::<(ObjectRef, Player)>()
    }
}

pub(crate) trait AttachmentControl {
    fn controls_attached(self) -> bool;
}

impl AttachmentControl for Card {
    fn controls_attached(self) -> bool {
        self.static_ability_groups().iter().any(|group| {
            group
                .fragments
                .iter()
                .any(|fragment| matches!(fragment, StaticAbilityFragment::ControlAttached))
        })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn attachment_matches(aura: &Object, source: ObjectRef, recipient: ObjectRef) -> bool {
    aura.zone == Zone::Battlefield
        && aura.generation == source.generation
        && aura.attached_to == Some(recipient)
}

/// Re-evaluate using the supplied actual or speculative object facts. Layer-six
/// removal cannot undo an effect that already started in layer two (CR613.6).
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn controllers<W: super::ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
) -> Vec<ControlBase> {
    let object = |id| world.object(id).clone();
    let Some(state) = world.controls() else {
        return Vec::new();
    };
    let present = |r: ObjectRef| {
        let o = object(r.card);
        o.zone == Zone::Battlefield && o.generation == r.generation
    };
    let mut result: Vec<_> = state
        .bases
        .iter()
        .copied()
        .filter(|row| present(row.object))
        .collect();
    let mut effects: Vec<_> = state
        .effects
        .iter()
        .filter(|row| {
            present(row.object)
                && row.attachment.is_none_or(|source| {
                    attachment_matches(&object(source.card), source, row.object)
                })
        })
        .map(|row| AppliedControl {
            object: row.object,
            controller: row.controller,
            source: None,
            source_condition: None,
            timestamp: row.timestamp,
        })
        .collect();
    if let Some(roles) = world.roles() {
        effects.extend(
            roles
                .source_linked_effects
                .iter()
                .filter(|row| {
                    row.kind.changes_control() && present(row.source) && present(row.recipient)
                })
                .map(|row| AppliedControl {
                    object: row.recipient,
                    controller: row.controller,
                    source: None,
                    source_condition: row
                        .kind
                        .ends_on_source_control_loss()
                        .then_some((row.source, row.controller)),
                    timestamp: row.timestamp,
                }),
        );
    }
    let mut timestamps = legality_work::table(None, world.game().state.objects.len());
    if let Some(roles) = world.roles() {
        for row in &roles.ability_timestamps {
            if present(row.source) {
                timestamps[row.source.card as usize].get_or_insert(row.timestamp);
            }
        }
    }
    #[cfg(feature = "test-support")]
    legality_work::control_attachment_visits(world.attachment_sources().len());
    for &id in world.attachment_sources() {
        let aura = object(id);
        let source = ObjectRef {
            card: id,
            generation: aura.generation,
        };
        if aura.zone != Zone::Battlefield || !aura.card.controls_attached() {
            continue;
        }
        let Some(target) = aura.attached_to.filter(|&r| present(r)) else {
            continue;
        };
        let timestamp = timestamps[id as usize].or_rollback("registered layer-two source");
        effects.push(AppliedControl {
            object: target,
            controller: aura.controller,
            source: Some(source),
            source_condition: None,
            timestamp,
        });
    }
    linear::order(&mut effects, |r| u128::from(r.timestamp));
    // Direct writes (including auras whose controller cannot change)
    // are independent. Their targets may overlap. Use the last write in
    // timestamp order and charge no dependency graph for these boards.
    let n = world.game().state.objects.len();
    let mut base = legality_work::table(usize::MAX, n);
    for (index, row) in result.iter().enumerate() {
        base[row.object.card as usize] = index;
    }
    let mut written = legality_work::table(false, n);
    for e in &effects {
        written[e.object.card as usize] = true;
    }
    let input_of = |effect: AppliedControl| {
        effect
            .source
            .or_else(|| effect.source_condition.map(|(source, _)| source))
    };
    // All collected inputs and recipients were checked against the live incarnation.
    // Each effect that reads a written controller joins both of its objects to
    // the graph. Keep every write to those objects, including direct writes
    // that compete with a dependent effect at a different timestamp.
    let mut participants = None;
    legality_work::charge(effects.len());
    #[cfg(feature = "test-support")]
    legality_work::control_batch_rows(effects.len());
    for &effect in &effects {
        if let Some(input) = input_of(effect).filter(|input| written[input.card as usize]) {
            let participants = participants.get_or_insert_with(|| {
                #[cfg(feature = "test-support")]
                legality_work::control_batch_rows(n);
                legality_work::table(false, n)
            });
            participants[input.card as usize] = true;
            participants[effect.object.card as usize] = true;
        }
    }
    let controller_of = |result: &[ControlBase], reference: ObjectRef| {
        result
            .get(base[reference.card as usize])
            .map_or_else(|| object(reference.card).controller, |row| row.controller)
    };
    let produces = |result: &[ControlBase], effect: AppliedControl| {
        effect
            .source
            .map_or(effect.controller, |source| controller_of(result, source))
    };
    let apply = |result: &mut [ControlBase], effect: AppliedControl| {
        if effect
            .source_condition
            .is_none_or(|(source, expected)| controller_of(result, source) == expected)
        {
            let controller = produces(result, effect);
            if let Some(row) = result.get_mut(base[effect.object.card as usize]) {
                row.controller = controller;
            }
        }
    };
    // Outside rows have disjoint recipients and read only unwritten sources.
    // They commute with the entire graph but retain their own timestamp order.
    let mut graph = Vec::new();
    #[cfg(feature = "test-support")]
    legality_work::control_batch_rows(effects.len());
    for effect in effects {
        if participants
            .as_ref()
            .is_some_and(|rows| rows[effect.object.card as usize])
        {
            graph.push(effect);
        } else {
            apply(&mut result, effect);
        }
    }

    let mut pending = legality_work::table(true, graph.len());
    let times: Vec<_> = graph.iter().map(|effect| effect.timestamp).collect();
    for _ in 0..graph.len() {
        // CR 613.8 requires a change to what an effect does. Use one
        // component pass per change, never one reachability search per pair.
        legality_work::product(graph.len(), graph.len());
        #[cfg(feature = "test-support")]
        legality_work::control_batch_rows(graph.len().saturating_mul(2));
        let mut dependencies = legality_work::table(Vec::new(), graph.len());
        for (index, &effect) in graph
            .iter()
            .enumerate()
            .filter(|(index, _)| pending[*index])
        {
            let Some(source) = input_of(effect) else {
                continue;
            };
            let before = controller_of(&result, source);
            #[cfg(feature = "test-support")]
            legality_work::control_batch_rows(graph.len());
            for (other, &candidate) in graph.iter().enumerate() {
                if index == other || !pending[other] || candidate.object != source {
                    continue;
                }
                let after = produces(&result, candidate);
                let changes = effect
                    .source_condition
                    .map_or(after != before, |(_, expected)| {
                        (after == expected) != (before == expected)
                    });
                if changes {
                    dependencies[index].push(other);
                }
            }
        }
        let chosen = ability_order::next_effect(&pending, &dependencies, &times);
        pending[chosen] = false;
        apply(&mut result, graph[chosen]);
    }
    result
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn ensure_control_base(&mut self, object: ObjectRef) {
        if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
            return;
        }
        let controller = self.state.objects[object.card as usize].controller;
        let state = self.state.controls.get_or_insert_with(Default::default);
        if !state.bases.iter().any(|row| {
            #[cfg(feature = "test-support")]
            legality_work::control_batch_rows(1);
            row.object == object
        }) {
            state.bases.push(ControlBase { object, controller });
        }
    }
    pub(super) fn ensure_control_bases(&mut self, objects: impl IntoIterator<Item = ObjectRef>) {
        let mut objects = objects.into_iter();
        let Some(first) = objects.next() else {
            return;
        };
        let Some(second) = objects.next() else {
            self.ensure_control_base(first);
            return;
        };
        let live = &self.state.objects;
        let state = self.state.controls.get_or_insert_with(Default::default);
        let mut known = linear::IdSet::default();
        for row in &state.bases {
            #[cfg(feature = "test-support")]
            legality_work::control_batch_rows(1);
            known.insert(linear::identity(Some(row.object)));
        }
        for object in [first, second].into_iter().chain(objects) {
            #[cfg(feature = "test-support")]
            legality_work::control_batch_rows(1);
            let current = &live[object.card as usize];
            if current.zone == Zone::Battlefield
                && current.generation == object.generation
                && known.insert(linear::identity(Some(object)))
            {
                state.bases.push(ControlBase {
                    object,
                    controller: current.controller,
                });
            }
        }
    }
    #[cfg(feature = "test-support")]
    pub(super) fn record_control(
        &mut self,
        object: ObjectRef,
        controller: Player,
        expires_turn: Option<u32>,
    ) {
        self.record_control_expiring(object, controller, expires_turn, None);
    }
    pub(super) fn record_control_expiring(
        &mut self,
        object: ObjectRef,
        controller: Player,
        expires_turn: Option<u32>,
        expires_after_next_turn: Option<NextTurnControlExpiry>,
    ) {
        self.add_control_effect(
            object,
            controller,
            expires_turn,
            expires_after_next_turn,
            None,
        );
    }

    fn add_control_effect(
        &mut self,
        object: ObjectRef,
        controller: Player,
        expires_turn: Option<u32>,
        expires_after_next_turn: Option<NextTurnControlExpiry>,
        attachment: Option<ObjectRef>,
    ) {
        self.ensure_control_base(object);
        let timestamp = self.next_role_timestamp();
        self.state
            .controls
            .as_mut()
            .or_rollback("controls")
            .effects
            .push(ControlEffect {
                object,
                controller,
                timestamp,
                expires_turn,
                expires_after_next_turn,
                attachment,
            });
        self.refresh_controllers();
    }

    pub(super) fn attachment_is_live(&self, source: ObjectRef, recipient: ObjectRef) -> bool {
        self.on_battlefield(recipient.card)
            && self.object_ref(recipient.card) == recipient
            && attachment_matches(&self.state.objects[source.card as usize], source, recipient)
    }

    pub(super) fn aura_attachment_triggers(
        &mut self,
        aura: &ObjectView,
        recipient: ObjectRef,
        sources: &[ObjectView],
    ) {
        if !ability_world::CharacteristicWorld::is_aura(self, aura.id)
            || !self.attachment_is_live(aura.reference, recipient)
        {
            return;
        }
        // The bearer observes its own attachment regardless of who owns or
        // controls the Aura. Sample after layer two, including control Auras.
        if self.has_trigger(recipient.card, |ability| {
            ability.condition.event() == TriggerCondition::AuraAttachesToSource
        }) {
            let bearer = self.object_view(recipient.card);
            for (index, ability) in bearer.trigger_templates() {
                if ability.condition.event() == TriggerCondition::AuraAttachesToSource {
                    self.queue_attachment_trigger(&bearer, index, aura, recipient);
                }
            }
        }
        let mut opposing_nonland = None;
        let mut controlled_creature = None;
        for source in sources.iter().filter(|source| {
            source.zone == Zone::Battlefield && source.controller == aura.controller
        }) {
            for (index, ability) in source.trigger_templates() {
                let qualifies = match ability.condition.event() {
                    TriggerCondition::ControlledAuraAttachesToOpponentNonland => *opposing_nonland
                        .get_or_insert_with(|| {
                            self.current_kinds(recipient.card) & 2 == 0
                                && self.state.objects[recipient.card as usize].controller
                                    != aura.controller
                                && self.object_mana_value(recipient.card)
                                    <= self.object_mana_value(aura.id)
                        }),
                    TriggerCondition::ControlledAuraAttachesToControlledCreature => {
                        *controlled_creature.get_or_insert_with(|| {
                            self.is_creature(recipient.card)
                                && self.state.objects[recipient.card as usize].controller
                                    == aura.controller
                        })
                    }
                    _ => false,
                };
                if qualifies {
                    self.queue_attachment_trigger(source, index, aura, recipient);
                }
            }
        }
    }

    pub(super) fn gain_control_while_event_aura_attached(&mut self, item: &SpellView) {
        let Some(event) = item.attachment_trigger.as_deref() else {
            return;
        };
        if self.exact_attachment_event_is_live(event) {
            self.add_control_effect(
                event.recipient,
                item.controller,
                None,
                None,
                Some(event.grantor),
            );
        }
    }

    pub(super) fn forget_control_attachment(&mut self, source: ObjectRef) {
        if let Some(state) = &mut self.state.controls {
            state.effects.retain(|row| row.attachment != Some(source));
        }
    }

    pub(super) fn refresh_controllers(&mut self) {
        self.refresh_controllers_after(None);
    }
    pub(super) fn forget_control_change_source(&mut self, id: CardId) {
        if let Some(roles) = &mut self.state.roles
            && let Some(sources) = &mut roles.control_change_sources
            && sources.contains(&id)
        {
            sources.retain(|&source| source != id);
            if sources.is_empty() {
                roles.control_change_sources = None;
            }
        }
    }
    pub(super) fn freeze_control_watch(&self) -> ControlWatch {
        ControlWatch {
            sources: self
                .state
                .roles
                .as_ref()
                .and_then(|roles| roles.control_change_sources.as_ref())
                .iter()
                .flat_map(|sources| sources.iter())
                .map(|&id| self.object_view(id))
                .collect(),
            attached: self
                .state
                .delayed_target_events
                .iter()
                .flat_map(|rows| rows.iter())
                .filter(|row| {
                    row.event == DelayedTargetEvent::ControlLostWhileAttached
                        && row.expires_turn == Some(self.state.turn)
                        && self.attached_to_controlled_creature(row.subject, row.packet.controller)
                })
                .map(|row| (row.subject, row.packet.controller))
                .collect(),
        }
    }
    pub(super) fn refresh_controllers_after(&mut self, watch: Option<ControlWatch>) {
        // Capture bases before projecting new attachment effects. The previous
        // cache still represents the world before this attachment changed.
        #[cfg(feature = "test-support")]
        legality_work::control_attachment_visits(self.state.attachment_sources.len());
        let targets: Vec<_> = self
            .state
            .attachment_sources
            .iter()
            .filter_map(|&id| {
                let object = &self.state.objects[id as usize];
                (object.zone == Zone::Battlefield && object.card.controls_attached())
                    .then_some(object.attached_to)
                    .flatten()
            })
            .collect();
        self.ensure_control_bases(targets.iter().copied());
        if self.state.controls.is_none() {
            self.refresh_copy_grant_availability();
            self.refresh_continuous_designations();
            return;
        }
        let mut changes = controllers(self);
        changes.retain(|row| {
            self.state.objects[row.object.card as usize].controller != row.controller
        });
        let control_changes = if !changes.is_empty() {
            let watch = watch.unwrap_or_else(|| self.freeze_control_watch());
            let observed = !watch.sources.is_empty() || !watch.attached.is_empty();
            let mut losses = Vec::new();
            for row in changes {
                if observed {
                    losses.push((
                        row.object,
                        self.state.objects[row.object.card as usize].controller,
                    ));
                }
                self.change_controller(row.object, row.controller);
            }
            observed.then_some((watch, losses))
        } else {
            None
        };
        let objects = &self.state.objects;
        let present = |reference: ObjectRef| {
            let object = &objects[reference.card as usize];
            matches!(object.zone, Zone::Battlefield | Zone::PhasedOut)
                && object.generation == reference.generation
        };
        let linked: Vec<_> = self
            .state
            .roles
            .as_ref()
            .into_iter()
            .flat_map(|r| &r.source_linked_effects)
            .filter(|row| row.kind.changes_control() && source_linked_effects::active(self, row))
            .map(|row| row.recipient)
            .collect();
        let state = self.state.controls.as_mut().or_rollback("controls");
        state.bases.retain(|row| present(row.object));
        state.effects.retain(|row| {
            present(row.object)
                && row.attachment.is_none_or(|source| {
                    attachment_matches(&objects[source.card as usize], source, row.object)
                })
        });
        let effects = &state.effects;
        let recipients = || {
            effects
                .iter()
                .map(|effect| effect.object)
                .chain(targets.iter().copied())
                .chain(linked.iter().copied())
        };
        let affected = (state.bases.len() > 1).then(|| {
            let mut affected = linear::IdSet::default();
            for object in recipients() {
                #[cfg(feature = "test-support")]
                legality_work::control_batch_rows(1);
                affected.insert(linear::identity(Some(object)));
            }
            affected
        });
        // A phased object retains its original baseline until it returns.
        // Its effect may have expired while its controller cache was frozen.
        state.bases.retain(|row| {
            objects[row.object.card as usize].zone == Zone::PhasedOut
                || affected.as_ref().map_or_else(
                    || {
                        recipients().any(|object| {
                            #[cfg(feature = "test-support")]
                            legality_work::control_batch_rows(1);
                            object == row.object
                        })
                    },
                    |affected| {
                        #[cfg(feature = "test-support")]
                        legality_work::control_batch_rows(1);
                        affected.contains(linear::identity(Some(row.object)))
                    },
                )
        });
        if state.bases.is_empty() {
            self.state.controls = None;
        }
        self.refresh_copy_grant_availability();
        self.refresh_continuous_designations();
        if let Some((watch, losses)) = control_changes {
            self.control_change_triggers(&watch, &losses);
        }
    }
    fn control_change_triggers(&mut self, watch: &ControlWatch, losses: &[(ObjectRef, Player)]) {
        // CR603.10d. One batch can take both the observer and other permanents
        // from the same player. Its original controller gets every trigger.
        for &(object, previous) in losses {
            for source in watch
                .sources
                .iter()
                .filter(|source| source.controller == previous)
            {
                for (index, ability) in source.trigger_templates() {
                    if ability.condition.event() == TriggerCondition::OpponentTakesPermanent
                        && self.queue_trigger(source, index)
                    {
                        let packet = self.state.pending_trigger_mut();
                        packet.refer_objects([object]);
                        packet.event_player = Some(previous.other());
                    }
                }
            }
        }
        self.delayed_target_control_losses(losses, &watch.attached);
    }
    pub(super) fn control_bytes(&self) -> usize {
        self.state.controls.as_ref().map_or(0, |state| {
            std::mem::size_of::<ControlState>()
                + state.bases.len() * std::mem::size_of::<ControlBase>()
                + state.effects.len() * std::mem::size_of::<ControlEffect>()
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn record_control_exchange(&mut self, first: ObjectRef, second: ObjectRef) {
        let controllers = [
            self.state.objects[first.card as usize].controller,
            self.state.objects[second.card as usize].controller,
        ];
        if controllers[0] == controllers[1] {
            return;
        }
        self.record_fixed_control_batch([(first, controllers[1]), (second, controllers[0])]);
    }
    pub(super) fn record_fixed_control_batch(
        &mut self,
        effects: impl IntoIterator<Item = (ObjectRef, Player)>,
    ) {
        let effects: Vec<_> = effects.into_iter().collect();
        let Some(&(first, _)) = effects.first() else {
            return;
        };
        let timestamp = self.next_role_timestamp();
        self.ensure_control_bases(effects.iter().map(|&(object, _)| object));
        let affected = (effects.len() > 1).then(|| {
            let mut affected = linear::IdSet::default();
            for &(object, _) in &effects {
                #[cfg(feature = "test-support")]
                legality_work::control_batch_rows(1);
                affected.insert(linear::identity(Some(object)));
            }
            affected
        });
        let changed = |object| {
            #[cfg(feature = "test-support")]
            legality_work::control_batch_rows(1);
            affected.as_ref().map_or(object == first, |affected| {
                affected.contains(linear::identity(Some(object)))
            })
        };
        // A later indefinite effect supersedes older temporary control.
        // Future temporary effects then start from this new baseline.
        self.forget_temporary_controls(changed);
        let state = self.state.controls.as_mut().or_rollback("controls");
        state.effects.retain(|row| {
            (row.expires_turn.is_none() && row.expires_after_next_turn.is_none())
                || !changed(row.object)
        });
        for (object, controller) in effects {
            state.effects.push(ControlEffect {
                object,
                controller,
                timestamp,
                expires_turn: None,
                expires_after_next_turn: None,
                attachment: None,
            });
        }
        self.refresh_controllers();
    }
}
