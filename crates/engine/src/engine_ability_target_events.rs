//! Target acquisition is an actual event; queries and provisional edits stay pure.
use super::*;
use std::cell::OnceCell;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct PreviousTargetAcquisitions {
    pub(super) binding: bool,
    pub(super) object: bool,
    pub(super) controller: bool,
}

#[derive(Default)]
pub(super) struct TargetObserverIndex {
    attached: linear::IdMap<Vec<CardId>>,
    controlled: [ControllerObservers; 2],
}

#[derive(Default)]
struct ControllerObservers {
    first_permanent: Vec<CardId>,
    later_permanent: Vec<CardId>,
    players: Vec<CardId>,
    creature_spells: Vec<CardId>,
}

impl TargetObserverIndex {
    fn build(game: &Game) -> Self {
        let mut index = Self::default();
        let Some(sources) = &game.state.ability_target_sources else {
            return index;
        };
        legality_work::relation_reads(sources.len());
        for &id in sources.iter() {
            if !game.on_battlefield(id) {
                continue;
            }
            let object = &game.state.objects[id as usize];
            let has = |matches: fn(TriggerCondition) -> bool| {
                game.has_trigger(id, |ability| matches(ability.condition.event()))
            };
            if let Some(recipient) = object.attached_to
                && has(|event| {
                    matches!(
                        event,
                        TriggerCondition::AttachedCreatureTargeted { .. }
                            | TriggerCondition::SelfEntersOrTargetedByAuraSpell {
                                enchanted_creature: true
                            }
                    )
                })
            {
                index
                    .attached
                    .entry(linear::identity(Some(recipient)))
                    .push(id);
            }
            let row = &mut index.controlled[object.controller.index()];
            if has(|event| {
                matches!(
                    event,
                    TriggerCondition::OpponentTargetsController
                        | TriggerCondition::OpponentTargetsControllerOrOtherPermanent
                        | TriggerCondition::OpponentTargetsControllerOrPermanents
                )
            }) {
                row.players.push(id);
            }
            if has(|event| event == TriggerCondition::OpponentTargetsControlledCreatureOrSpell) {
                row.creature_spells.push(id);
            }
            if has(|event| {
                matches!(
                    event,
                    TriggerCondition::ControlledCreatureSubtypeTargeted(_)
                        | TriggerCondition::ControlledCreatureTargetedBySpell
                        | TriggerCondition::OpponentTargetsControlledCreature
                        | TriggerCondition::OpponentSpellTargetsControlledCreatureWithCounter(_)
                        | TriggerCondition::OpponentTargetsControlledCreatureOrSpell
                        | TriggerCondition::OpponentTargetsControlledPermanent
                        | TriggerCondition::OpponentTargetsControllerOrOtherPermanent
                )
            }) {
                row.first_permanent.push(id);
                row.later_permanent.push(id);
            } else if has(|event| event == TriggerCondition::OpponentTargetsControllerOrPermanents)
            {
                row.first_permanent.push(id);
            }
        }
        index
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type Sources = Option<SharedVec<CardId>>;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(sources: &Sources) -> usize {
    sources.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<CardId>>() + rows.len() * std::mem::size_of::<CardId>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn crime_target(&self, player: Player, bound: BoundTarget) -> bool {
        match bound.target {
            Target::Player(target) => target != player,
            Target::Card(id) => bound.object.is_some_and(|reference| {
                self.state.objects.get(id as usize).is_some_and(|object| {
                    self.object_ref(id) == reference
                        && match object.zone {
                            Zone::Battlefield => object.controller != player,
                            Zone::Graveyard => object.is_card() && object.owner != player,
                            _ => false,
                        }
                })
            }),
            Target::Spell(_) | Target::Stack(_) => self
                .bound_stack_item(&bound)
                .is_some_and(|target| target.controller != player),
        }
    }

    pub(super) fn record_committed_crime(&mut self, item: &SpellView) {
        let committed = !item.is_copy
            && match item.kind {
                StackKind::Spell => item.cast.is_some(),
                StackKind::ActivatedAbility { .. } | StackKind::TriggeredAbility { .. } => true,
                _ => false,
            };
        if !committed
            || (self.state.players[item.controller.index()].committed_crime_this_turn
                && self.state.ability_target_sources.is_none())
            || !item
                .targets
                .iter()
                .any(|&target| self.crime_target(item.controller, target))
        {
            return;
        }
        self.state.players[item.controller.index()].committed_crime_this_turn = true;
        let sources: Vec<_> = self
            .state
            .ability_target_sources
            .iter()
            .flat_map(|sources| sources.iter().copied())
            .filter(|&id| {
                let object = &self.state.objects[id as usize];
                object.controller == item.controller
                    && self.has_trigger(id, |a| {
                        a.condition.event() == TriggerCondition::CommittedCrime
                    })
            })
            .collect();
        for id in sources {
            let source = self.object_view(id);
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::CommittedCrime {
                    self.queue_trigger(&source, index);
                }
            }
        }
    }
    pub(super) fn register_ability_target_source(&mut self, id: CardId) {
        let zone = self.state.objects[id as usize].zone;
        if self.has_trigger(id, |a| {
            let event = a.condition.event();
            match zone {
                Zone::Battlefield => {
                    a.condition.origin() != Some(TargetZone::Graveyard)
                        && matches!(
                        event,
                        TriggerCondition::CommittedCrime
                            | TriggerCondition::ControlledAbilityTargetsPlayerOrPermanent
                            | TriggerCondition::OtherCreatureTargetedByControlledLandAbility { .. }
                            | TriggerCondition::SelfEntersOrTargetedByAuraSpell {
                                enchanted_creature: true
                            }
                            | TriggerCondition::ControlledCreatureTargetedByBackup
                            | TriggerCondition::ControlledCreatureTargetedBySpell
                            | TriggerCondition::ControlledCreatureSubtypeTargeted(_)
                            | TriggerCondition::AttachedCreatureTargeted { .. }
                            | TriggerCondition::OpponentTargetsControlledCreatureOrSpell
                            | TriggerCondition::OpponentTargetsControlledCreature
                            | TriggerCondition::OpponentSpellTargetsControlledCreatureWithCounter(
                                _
                            )
                            | TriggerCondition::OpponentTargetsController
                            | TriggerCondition::OpponentTargetsControllerOrPermanents
                            | TriggerCondition::OpponentTargetsControlledPermanent
                            | TriggerCondition::OpponentTargetsControllerOrOtherPermanent
                    )
                }
                Zone::Graveyard => {
                    a.condition.origin() == Some(TargetZone::Graveyard)
                        && event == TriggerCondition::CommittedCrime
                }
                _ => false,
            }
        }) {
            let sources = self.state.ability_target_sources.get_or_insert_default();
            if !sources.contains(&id) {
                sources.push(id);
            }
        }
    }
    pub(super) fn forget_ability_target_source(&mut self, id: CardId) {
        if let Some(sources) = &mut self.state.ability_target_sources {
            sources.retain(|&source| source != id);
            if sources.is_empty() {
                self.state.ability_target_sources = None;
            }
        }
    }
    pub(super) fn enchanted_creature_targeted(
        &mut self,
        item: &SpellView,
        target: ObjectRef,
        aura_spell: bool,
        observers: Option<&OnceCell<TargetObserverIndex>>,
    ) {
        let Some(sources) = &self.state.ability_target_sources else {
            return;
        };
        if !self.is_creature(target.card) {
            return;
        }
        let ids = if let Some(observer_index) = observers {
            observer_index
                .get_or_init(|| TargetObserverIndex::build(self))
                .attached
                .get(linear::identity(Some(target)))
                .map_or(&[][..], Vec::as_slice)
        } else {
            sources.as_slice()
        };
        legality_work::relation_reads(ids.len());
        let listeners: Vec<_> = legality_work::rows(ids)
            .iter()
            .copied()
            .filter(|&id| {
                self.on_battlefield(id)
                    && self.state.objects[id as usize].attached_to == Some(target)
            })
            .map(|id| self.object_view(id))
            .collect();
        for source in listeners {
            for (index, ability) in source.trigger_templates() {
                if let TriggerCondition::AttachedCreatureTargeted { spells_only } =
                    ability.condition.event()
                {
                    if (!spells_only || item.kind == StackKind::Spell)
                        && !matches!(item.kind, StackKind::InherentRule { .. })
                        && self.queue_trigger(&source, index)
                    {
                        self.bind_trigger_damage_actor(target);
                    }
                } else if aura_spell
                    && matches!(
                        ability.condition.event(),
                        TriggerCondition::SelfEntersOrTargetedByAuraSpell {
                            enchanted_creature: true
                        }
                    )
                    && self.queue_trigger(&source, index)
                {
                    let packet = self.state.pending_trigger_mut();
                    packet.refer_objects(Some(target));
                    packet.refer_sources(item.semantic_stack_reference());
                }
            }
        }
    }

    pub(super) fn controlled_ability_target_acquired(
        &mut self,
        item: &SpellView,
        bound: BoundTarget,
    ) {
        if self.state.ability_target_sources.is_none() || item.kind == StackKind::Spell {
            return;
        }
        let qualified = match bound.target {
            Target::Player(_) => true,
            Target::Card(id) => bound
                .object
                .is_some_and(|object| self.on_battlefield(id) && self.object_ref(id) == object),
            Target::Spell(_) | Target::Stack(_) => false,
        };
        if !qualified {
            return;
        }
        // Copies can have a different controller from their source. A change of targets
        // observes the land's current characteristics, or its last known facts if it left.
        let land = item.source.and_then(|source| {
            let (name, controller) = if self.object_ref(source.id) == source.object {
                if !self.on_battlefield(source.id) || self.current_kinds(source.id) & 2 == 0 {
                    return None;
                }
                (
                    self.object_name(source.id),
                    self.state.objects[source.id as usize].controller,
                )
            } else if source.facts.battlefield && source.facts.kinds & 2 != 0 {
                (source.facts.name, source.facts.controller)
            } else {
                return None;
            };
            bound
                .object
                .filter(|object| self.is_creature(object.card))
                .map(|target| (name, controller, target))
        });
        let sources: Vec<_> = self
            .state
            .ability_target_sources
            .as_ref()
            .into_iter()
            .flat_map(|rows| rows.iter())
            .filter(|&&id| {
                let controller = self.state.objects[id as usize].controller;
                self.on_battlefield(id)
                    && (controller == item.controller
                        || land
                            .is_some_and(|(_, land_controller, _)| controller == land_controller))
            })
            .map(|&id| self.object_view(id))
            .collect();
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                let event = ability.condition.event();
                if let TriggerCondition::OtherCreatureTargetedByControlledLandAbility { name } =
                    event
                    && let Some((current_name, controller, target)) = land
                    && name == current_name
                    && controller == source.controller
                    && target != source.reference
                    && self.queue_trigger(&source, index)
                {
                    let packet = self.state.pending_trigger_mut();
                    packet.refer_objects([target]);
                    packet.refer_sources(item.semantic_stack_reference());
                }
                if event == TriggerCondition::ControlledAbilityTargetsPlayerOrPermanent
                    && source.controller == item.controller
                    && self.queue_trigger(&source, index)
                {
                    let packet = self.state.pending_trigger_mut();
                    packet.refer_sources(item.semantic_stack_reference());
                    packet.refer_objects(bound.object);
                }
            }
        }
    }
    pub(super) fn backup_target_acquired(&mut self, item: &SpellView, bound: BoundTarget) {
        if !item.is_backup() || self.state.ability_target_sources.is_none() {
            return;
        }
        let Some(recipient) = bound.object else {
            return;
        };
        if !self.on_battlefield(recipient.card)
            || self.object_ref(recipient.card) != recipient
            || !self.is_creature(recipient.card)
        {
            return;
        }
        let controller = self.state.objects[recipient.card as usize].controller;
        let sources = self
            .state
            .ability_target_sources
            .iter()
            .flat_map(|rows| rows.iter().copied())
            .filter(|&id| {
                self.on_battlefield(id)
                    && self.state.objects[id as usize].controller == controller
                    && self.has_trigger(id, |ability| {
                        ability.condition.event()
                            == TriggerCondition::ControlledCreatureTargetedByBackup
                    })
            })
            .map(|id| self.object_view(id))
            .collect::<Vec<_>>();
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::ControlledCreatureTargetedByBackup
                    && self.queue_trigger(&source, index)
                {
                    let packet = self.state.pending_trigger_mut();
                    packet.related_stack = Some(StackLink {
                        id: item.id,
                        controller: item.controller,
                    });
                    packet.refer_objects([recipient]);
                }
            }
        }
    }

    fn controller_of_targeted_player_or_permanent(&self, bound: BoundTarget) -> Option<Player> {
        match bound.target {
            Target::Player(player) => Some(player),
            Target::Card(id)
                if bound.object.is_some_and(|object| {
                    self.on_battlefield(id) && self.object_ref(id) == object
                }) =>
            {
                Some(self.state.objects[id as usize].controller)
            }
            _ => None,
        }
    }

    /// Dispatch a newly targeted player, permanent or creature spell to its controller’s observers.
    pub(super) fn controlled_target_acquired(
        &mut self,
        item: &SpellView,
        bound: BoundTarget,
        controller_already_targeted: bool,
        observers: Option<&OnceCell<TargetObserverIndex>>,
    ) {
        let Some(sources) = &self.state.ability_target_sources else {
            return;
        };
        let target = match bound.target {
            Target::Player(player) => Some((player, false)),
            Target::Card(id)
                if bound
                    .object
                    .is_some_and(|r| self.on_battlefield(id) && self.object_ref(id) == r) =>
            {
                Some((
                    self.state.objects[id as usize].controller,
                    self.is_creature(id),
                ))
            }
            Target::Spell(_) | Target::Stack(_) => self
                .bound_stack_item(&bound)
                .filter(|target| {
                    target.kind == StackKind::Spell
                        && target
                            .source
                            .is_some_and(|source| source.card.is_creature())
                })
                .map(|target| (target.controller, true)),
            _ => None,
        };
        let Some((controller, creature)) = target else {
            return;
        };
        let opponent = item.controller != controller;
        let permanent = matches!(bound.target, Target::Card(_));
        if !opponent && (!permanent || !creature) {
            return;
        }
        let ids = if let Some(observer_index) = observers {
            let row = &observer_index
                .get_or_init(|| TargetObserverIndex::build(self))
                .controlled[controller.index()];
            match bound.target {
                Target::Player(_) => row.players.as_slice(),
                Target::Card(_) if controller_already_targeted => row.later_permanent.as_slice(),
                Target::Card(_) => row.first_permanent.as_slice(),
                Target::Spell(_) | Target::Stack(_) => row.creature_spells.as_slice(),
            }
        } else {
            sources.as_slice()
        };
        legality_work::relation_reads(ids.len());
        let sources: Vec<_> = legality_work::rows(ids)
            .iter()
            .filter(|&&id| {
                self.on_battlefield(id)
                    && self.state.objects[id as usize].controller == controller
                    && (!matches!(bound.target, Target::Player(_))
                        || self.has_trigger(id, |ability| {
                            matches!(
                                ability.condition.event(),
                                TriggerCondition::OpponentTargetsController
                                    | TriggerCondition::OpponentTargetsControllerOrOtherPermanent
                                    | TriggerCondition::OpponentTargetsControllerOrPermanents
                            )
                        }))
            })
            .map(|&id| self.object_view(id))
            .collect();
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                let event = ability.condition.event();
                let matched = match event {
                    TriggerCondition::ControlledCreatureSubtypeTargeted(subtype) => {
                        creature
                            && !matches!(item.kind, StackKind::InherentRule { .. })
                            && matches!(bound.target, Target::Card(id) if self.has_subtype(id, subtype))
                    }
                    TriggerCondition::ControlledCreatureTargetedBySpell => {
                        creature && permanent && item.kind == StackKind::Spell
                    }
                    TriggerCondition::OpponentTargetsControlledCreature => {
                        opponent && creature && permanent
                    }
                    TriggerCondition::OpponentSpellTargetsControlledCreatureWithCounter(kind) => {
                        opponent
                            && creature
                            && item.kind == StackKind::Spell
                            && matches!(bound.target, Target::Card(id) if self.counter_count(id, kind) > 0)
                    }
                    TriggerCondition::OpponentTargetsControlledCreatureOrSpell => {
                        opponent && creature
                    }
                    TriggerCondition::OpponentTargetsControlledPermanent => opponent && permanent,
                    TriggerCondition::OpponentTargetsController => {
                        opponent
                            && !matches!(item.kind, StackKind::InherentRule { .. })
                            && matches!(bound.target, Target::Player(_))
                    }
                    TriggerCondition::OpponentTargetsControllerOrPermanents => {
                        opponent
                            && (permanent || matches!(bound.target, Target::Player(_)))
                            && !controller_already_targeted
                    }
                    TriggerCondition::OpponentTargetsControllerOrOtherPermanent => {
                        opponent
                            && (matches!(bound.target, Target::Player(_))
                                || permanent && bound.object != Some(source.reference))
                    }
                    _ => false,
                };
                if matched && self.queue_trigger(&source, index) {
                    let packet = self.state.pending_trigger_mut();
                    if matches!(
                        event,
                        TriggerCondition::ControlledCreatureSubtypeTargeted(_)
                    ) {
                        packet.entering_object = bound.object;
                    }
                    if event == TriggerCondition::OpponentTargetsControllerOrPermanents {
                        packet.event_player = Some(item.controller);
                    }
                    if matches!(
                        event,
                        TriggerCondition::OpponentTargetsController
                            | TriggerCondition::OpponentTargetsControllerOrOtherPermanent
                            | TriggerCondition::OpponentTargetsControllerOrPermanents
                    ) {
                        packet.related_stack = Some(StackLink {
                            id: item.id,
                            controller: item.controller,
                        });
                    }
                    if matches!(
                        event,
                        TriggerCondition::OpponentTargetsControlledCreatureOrSpell
                            | TriggerCondition::OpponentTargetsControllerOrOtherPermanent
                    ) {
                        // These abilities refer to the stack object that acquired the target.
                        packet.refer_sources(item.semantic_stack_reference());
                        packet.refer_objects(bound.object);
                    } else {
                        packet.refer_objects(bound.object);
                        packet.refer_sources(item.semantic_stack_reference());
                    }
                }
            }
        }
    }
    pub(super) fn target_becomes_bound(&mut self, item: &SpellView, bound: BoundTarget) {
        let mut previous = PreviousTargetAcquisitions::default();
        let controller = self
            .state
            .ability_target_sources
            .is_some()
            .then(|| self.controller_of_targeted_player_or_permanent(bound))
            .flatten();
        for &old in legality_work::rows(&item.targets) {
            previous.binding |= old.target == bound.target && old.object == bound.object;
            previous.object |= bound.object.is_some() && old.object == bound.object;
            if let Some(controller) = controller
                && !previous.controller
            {
                previous.controller =
                    self.controller_of_targeted_player_or_permanent(old) == Some(controller);
            }
        }
        self.target_acquisition_event(item, bound, previous, None);
    }

    /// Commit only final entity acquisitions, independent of target group/slot.
    /// A new copied ability uses an empty previous set, exactly like a new spell.
    pub(super) fn acquire_stack_target_set(&mut self, item: &SpellView, previous: &[BoundTarget]) {
        let mut bindings = linear::IdMap::<linear::IdSet>::default();
        let mut objects = linear::IdSet::default();
        legality_work::relation_reads(previous.len() + item.targets.len());
        for bound in legality_work::rows(previous) {
            bindings
                .entry(linear::target(bound.target))
                .insert(linear::identity(bound.object));
            if bound.object.is_some() {
                objects.insert(linear::identity(bound.object));
            }
        }
        let has_observers = self.state.ability_target_sources.is_some();
        // Trigger dispatch can enqueue packets but does not change attachments,
        // live controllers, or registered sources within this acquisition batch.
        let observers = OnceCell::new();
        let observers = (item.targets.len() > 1 && has_observers).then_some(&observers);
        let mut acquired_controllers = [false; 2];
        for &bound in legality_work::rows(&item.targets) {
            let object = linear::identity(bound.object);
            if !bindings.entry(linear::target(bound.target)).insert(object) {
                continue;
            }
            let controller = has_observers
                .then(|| self.controller_of_targeted_player_or_permanent(bound))
                .flatten();
            let history = PreviousTargetAcquisitions {
                binding: false,
                object: bound.object.is_some() && !objects.insert(object),
                controller: controller.is_some_and(|player| acquired_controllers[player.index()]),
            };
            self.target_acquisition_event(item, bound, history, observers);
            if let Some(controller) = controller {
                acquired_controllers[controller.index()] = true;
            }
        }
    }
}
