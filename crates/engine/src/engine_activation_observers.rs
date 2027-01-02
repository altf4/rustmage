//! Actual committed activations, distinct from resolution, copies and funding.
use super::*;
use crate::cards::{StaticAbilityFragment, TriggerLimit};
use ability_world::CharacteristicWorld;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn register_activation_observer(&mut self, id: CardId) {
        if self.has_trigger(id, |ability| {
            matches!(
                ability.condition.event(),
                TriggerCondition::CreatureAbilityActivated
                    | TriggerCondition::ManaAbilityResolved
                    | TriggerCondition::NonbasicLandTappedForMana
                    | TriggerCondition::AbilityActivatedTargetingCreatureOrPlayer
                    | TriggerCondition::NinjutsuActivated
                    | TriggerCondition::SelfOutlastActivated
                    | TriggerCondition::ActivatedEmbalmOrEternalize
                    | TriggerCondition::BoastActivatedBy(_)
                    | TriggerCondition::NonmanaAbilityActivated
                    | TriggerCondition::NonmanaAbilityActivatedBy(_)
                    | TriggerCondition::NonmanaBattlefieldAbilityActivatedBy { .. }
                    | TriggerCondition::OpponentCastsOrActivatesChosenName
                    | TriggerCondition::ExhaustAbilityActivated
                    | TriggerCondition::LoyaltyAbilityActivated
                    | TriggerCondition::LoyaltyAbilityActivatedOfPlaneswalkerSubtype(_)
                    | TriggerCondition::AbilityActivatedOfPlaneswalkerSubtype(_)
                    | TriggerCondition::LoyaltyAbilityActivatedRemoving(_)
                    | TriggerCondition::OpponentLoyaltyAbilityActivated
            )
        }) {
            let sources = self.state.activation_observers.get_or_insert_default();
            if !sources.contains(&id) {
                sources.push(id);
            }
        }
    }
    pub(super) fn forget_activation_observer(&mut self, id: CardId) {
        if let Some(sources) = &mut self.state.activation_observers {
            sources.retain(|&source| source != id);
            if sources.is_empty() {
                self.state.activation_observers = None;
            }
        }
    }
    pub(super) fn creature_ability_activated(
        &mut self,
        actor: Player,
        creature: bool,
        object: ObjectRef,
        stack: Option<DamageSourceRef>,
    ) {
        if !creature
            || self
                .state
                .cast_rollback
                .as_ref()
                .is_some_and(|r| r.replay.is_some())
        {
            return;
        }
        let Some(ids) = &self.state.activation_observers else {
            return;
        };
        let observers: Vec<_> = ids
            .iter()
            .filter(|&&id| {
                self.on_battlefield(id) && self.state.objects[id as usize].controller == actor
            })
            .map(|&id| self.object_view(id))
            .collect();
        for source in observers {
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::CreatureAbilityActivated
                    && self.queue_trigger(&source, index)
                {
                    let packet = self.state.pending_trigger_mut();
                    packet.refer_objects([object]);
                    packet.refer_sources(stack);
                }
            }
        }
    }
    pub(super) fn planeswalker_ability_activated(
        &mut self,
        actor: Player,
        object: ObjectRef,
        before_costs: Option<DamageFacts>,
        stack: Option<DamageSourceRef>,
    ) {
        let Some(ids) = &self.state.activation_observers else {
            return;
        };
        if self
            .state
            .cast_rollback
            .as_ref()
            .is_some_and(|r| r.replay.is_some())
        {
            return;
        }
        let (definition, subtypes) =
            if self.on_battlefield(object.card) && self.object_ref(object.card) == object {
                if self.current_kinds(object.card) & crate::cards::PLANESWALKER_KIND == 0 {
                    return;
                }
                (
                    self.definition(object.card),
                    self.granted_subtypes(object.card),
                )
            } else if let Some(facts) = before_costs
                && facts.battlefield
                && facts.kinds & crate::cards::PLANESWALKER_KIND != 0
            {
                (facts.card, facts.granted_subtypes)
            } else {
                return;
            };
        let observers: Vec<_> = ids
            .iter()
            .filter(|&&id| {
                self.on_battlefield(id) && self.state.objects[id as usize].controller == actor
            })
            .map(|&id| self.object_view(id))
            .collect();
        for source in observers {
            for (index, ability) in source.trigger_templates() {
                if let TriggerCondition::AbilityActivatedOfPlaneswalkerSubtype(subtype) =
                    ability.condition.event()
                    && subtypes.has(definition, subtype)
                    && self.queue_trigger(&source, index)
                {
                    let packet = self.state.pending_trigger_mut();
                    packet.refer_objects([object]);
                    packet.refer_sources(stack);
                }
            }
        }
    }

    /// This event has exactly one possible observing permanent. Keep it
    /// out of the global activation observer list on wide mana boards.
    pub(super) fn source_tapped_for_mana(&mut self, actor: Player, object: ObjectRef) {
        if !self.on_battlefield(object.card)
            || self.object_ref(object.card) != object
            || self.state.objects[object.card as usize].controller != actor
            || self
                .state
                .cast_rollback
                .as_ref()
                .is_some_and(|r| r.replay.is_some())
            || !self.has_trigger(object.card, |a| {
                a.condition.event() == TriggerCondition::SelfTappedForMana
            })
        {
            return;
        }
        let source = self.object_view(object.card);
        for (index, ability) in source.trigger_templates() {
            if ability.condition.event() == TriggerCondition::SelfTappedForMana
                && self.queue_trigger(&source, index)
            {
                self.state.pending_trigger_mut().event_player = Some(actor);
            }
        }
    }

    pub(super) fn nonbasic_land_tapped_for_mana(&mut self, actor: Player, land: ObjectRef) {
        let Some(ids) = &self.state.activation_observers else {
            return;
        };
        // Retained mana already carries its original, frozen trigger packets.
        if self
            .state
            .cast_rollback
            .as_ref()
            .is_some_and(|rollback| rollback.replay.is_some())
        {
            return;
        }
        let event = TriggerCondition::NonbasicLandTappedForMana;
        let observers: Vec<_> = ids
            .iter()
            .copied()
            .filter(|&id| {
                self.on_battlefield(id)
                    && self.has_trigger(id, |ability| ability.condition.event() == event)
            })
            .collect();
        for (source, grant) in self.indexed_trigger_sources(&observers) {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() == event
                    && self.queue_trigger_from(&source, index, grant.map(Box::new))
                {
                    let packet = self.state.pending_trigger_mut();
                    packet.event_player = Some(actor);
                    packet.refer_objects([land]);
                }
            }
        }
    }

    pub(super) fn mana_ability_resolved(&mut self, object: ObjectRef, amount: u64) {
        let Some(ids) = &self.state.activation_observers else {
            return;
        };
        if self
            .state
            .cast_rollback
            .as_ref()
            .is_some_and(|rollback| rollback.replay.is_some())
            || !self.on_battlefield(object.card)
            || self.object_ref(object.card) != object
        {
            return;
        }
        let query = self.characteristic_query();
        let mut triggers = Vec::new();
        let observes = |condition: TriggerCondition| {
            condition.event() == TriggerCondition::ManaAbilityResolved
        };
        for &id in ids {
            let provider = &self.state.objects[id as usize];
            if provider.zone != Zone::Battlefield {
                continue;
            }
            if id == object.card {
                triggers.extend(self.object_view(id).trigger_templates().filter_map(
                    |(index, template)| {
                        (observes(template.condition) && !template.condition.is_granted())
                            .then_some((index, None))
                    },
                ));
            }
            let grantor = self.object_ref(id);
            for (index, group) in provider.card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    let StaticAbilityFragment::ControlledCreatureTrigger { ability, .. } =
                        *fragment
                    else {
                        continue;
                    };
                    let Some(template) = provider.card.triggers().get(usize::from(ability)) else {
                        continue;
                    };
                    if !observes(template.condition)
                        || !template.condition.is_granted()
                        || query.controlled_trigger_ability(grantor, object.card, *fragment)
                            != Some(ability)
                        || !query.continuous_group_available(grantor, index, group)
                    {
                        continue;
                    }
                    triggers.push((
                        usize::from(ability),
                        Some(Box::new(AttachmentTriggerView {
                            grantor,
                            granting_card: provider.card,
                            recipient: object,
                            defender: None,
                            static_origin: None,
                            granted: true,
                            origin: self.copied_grant_origin(grantor),
                        })),
                    ));
                }
            }
        }
        if triggers.is_empty() {
            return;
        }
        let source = self.object_view(object.card);
        for (index, grant) in triggers {
            if self.queue_trigger_from(&source, index, grant) {
                let packet = self.state.pending_trigger_mut();
                packet.set_event_object(EventObjectView {
                    object,
                    facts: EventObjectFacts::ManaAbilityOutput(amount),
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                });
            }
        }
    }

    pub(super) fn allow_source_loyalty_twice_if_returned(&mut self, item: &SpellView) {
        if self.state.active_resolution().moved_count != Some(1) {
            return;
        }
        let Some(source) = item.source else {
            return;
        };
        let object = &mut self.state.objects[source.id as usize];
        if object.generation == source.object.generation
            && matches!(object.zone, Zone::Battlefield | Zone::PhasedOut)
        {
            object.loyalty_usage.enable_two(item.controller);
        }
    }

    pub(super) fn committed_activation_observers(&mut self, item: &SpellView) {
        self.commit_activation_use(item);
        self.committed_exhaust_activation(item);
        let Some(identity) = item.source else {
            return;
        };
        if matches!(item.kind, StackKind::ActivatedAbility { .. }) && !item.is_copy {
            self.record_permanent_activation(identity.object);
            self.record_artifact_activation(
                item.controller,
                identity.object,
                item.began_artifact_activation(),
            );
        }
        if let StackKind::ActivatedAbility { ability } = item.kind
            && !item.is_copy
            && identity.card.activation(ability).cost.loyalty.is_some()
        {
            let source_zone = identity.card.activation(ability).source_zone();
            if let Some(object) = self.state.objects.get_mut(identity.object.card as usize)
                && object.generation == identity.object.generation
                && object.zone == source_zone
                && object.loyalty_usage.record_use()
            {
                self.record_repeated_loyalty_use(identity.object);
            }
        }
        if let StackKind::ActivatedAbility { ability } = item.kind
            && !item.is_copy
            && identity.card.activation(ability).cost.loyalty.is_some()
            && !self
                .state
                .cast_rollback
                .as_ref()
                .is_some_and(|r| r.replay.is_some())
        {
            let player = &mut self.state.players[item.controller.index()];
            player.loyalty_ability_activated_this_turn = true;
            player.planeswalker_loyalty_activated_this_turn |= identity.facts.battlefield
                && identity.facts.kinds & crate::cards::PLANESWALKER_KIND != 0;
            self.capture_delayed_activation_copies(
                item,
                TriggerCondition::DelayedInstantSorceryOrLoyalty,
            );
        }
        if self.state.activation_observers.is_none() {
            return;
        }
        let StackKind::ActivatedAbility {
            ability: ability_index,
        } = item.kind
        else {
            return;
        };
        if item.is_copy {
            return;
        }
        self.planeswalker_ability_activated(
            item.controller,
            identity.object,
            Some(identity.facts),
            item.semantic_stack_reference(),
        );
        if !self
            .state
            .cast_rollback
            .as_ref()
            .is_some_and(|rollback| rollback.replay.is_some())
        {
            let named: Vec<_> = self
                .state
                .activation_observers
                .as_ref()
                .or_rollback("activation observers")
                .iter()
                .filter(|&&id| {
                    self.on_battlefield(id)
                        && self.state.objects[id as usize].controller != item.controller
                })
                .map(|&id| self.object_view(id))
                .collect();
            for source in named {
                let matches_name = matches!(
                    source.entry_choice,
                    Some(EntryChoiceValue::CardName(name)) if name.matches(identity.facts.name)
                );
                if !matches_name {
                    continue;
                }
                for (index, ability) in source.trigger_templates() {
                    if ability.condition.event()
                        == TriggerCondition::OpponentCastsOrActivatesChosenName
                        && self.queue_trigger(&source, index)
                    {
                        self.state.pending_trigger_mut().event_player = Some(item.controller);
                    }
                }
            }
        }
        if identity
            .card
            .activation(ability_index)
            .mana_production()
            .is_none()
            && !self
                .state
                .cast_rollback
                .as_ref()
                .is_some_and(|r| r.replay.is_some())
        {
            let mut battlefield_kinds = None;
            let embalm_or_eternalize = identity
                .card
                .activation(ability_index)
                .is_embalm_or_eternalize();
            let observers: Vec<_> = self
                .state
                .activation_observers
                .as_ref()
                .or_rollback("activation observers")
                .iter()
                .filter(|&&id| self.on_battlefield(id))
                .map(|&id| self.object_view(id))
                .collect();
            for source in observers {
                let own = source.controller == item.controller;
                for (index, ability) in source.trigger_templates() {
                    let event = ability.condition.event();
                    let qualifies = match event {
                        TriggerCondition::NinjutsuActivated => {
                            own && identity.card.activation(ability_index).is_ninjutsu()
                        }
                        TriggerCondition::SelfOutlastActivated => {
                            own && source.reference == identity.object
                                && matches!(
                                    identity.card.activation(ability_index).program.first(),
                                    Some(Instruction::ActivationOutlast)
                                )
                        }
                        TriggerCondition::BoastActivatedBy(relation) => {
                            relation.matches(source.controller, item.controller)
                                && identity.card.activation(ability_index).guard
                                    == ActivationGuard::Boast
                        }
                        TriggerCondition::ActivatedEmbalmOrEternalize => {
                            own && embalm_or_eternalize
                        }
                        TriggerCondition::NonmanaAbilityActivated => own,
                        TriggerCondition::NonmanaAbilityActivatedBy(relation) => {
                            relation.matches(source.controller, item.controller)
                        }
                        TriggerCondition::NonmanaBattlefieldAbilityActivatedBy {
                            relation,
                            kinds,
                        } => {
                            if !relation.matches(source.controller, item.controller) {
                                continue;
                            }
                            let source_kinds = *battlefield_kinds.get_or_insert_with(|| {
                                if !identity.facts.battlefield {
                                    return 0;
                                }
                                if self.on_battlefield(identity.id)
                                    && self.object_ref(identity.id) == identity.object
                                {
                                    self.current_kinds(identity.id)
                                } else {
                                    // The source may have moved while paying the costs.
                                    identity.facts.kinds
                                }
                            });
                            source_kinds & kinds != 0
                        }
                        TriggerCondition::AbilityActivatedTargetingCreatureOrPlayer if own => {
                            item.targets.iter().any(|bound| match bound.target {
                                Target::Player(_) => true,
                                Target::Card(id) => {
                                    self.same_target_object(*bound)
                                        && self.on_battlefield(id)
                                        && self.is_creature(id)
                                }
                                _ => false,
                            })
                        }
                        _ => false,
                    };
                    if qualifies && self.queue_trigger(&source, index) {
                        if matches!(
                            event,
                            TriggerCondition::ActivatedEmbalmOrEternalize
                                | TriggerCondition::SelfOutlastActivated
                        ) {
                            continue;
                        }
                        let trigger = self.state.pending_trigger_mut();
                        if matches!(
                            event,
                            TriggerCondition::NonmanaAbilityActivatedBy(_)
                                | TriggerCondition::NonmanaBattlefieldAbilityActivatedBy { .. }
                                | TriggerCondition::BoastActivatedBy(_)
                        ) {
                            trigger.event_player = Some(item.controller);
                        }
                        trigger.copy_event = Some(Box::new(CopyEvent {
                            spell: item.clone(),
                            amount: 1,
                        }));
                    }
                }
            }
        }
        // Borrowing changes the ability definition, not the actual activating object.
        // A creature CARD cycling from hand is not a creature permanent.
        let creature = if self.on_battlefield(identity.object.card)
            && self.object_ref(identity.object.card) == identity.object
        {
            self.is_creature(identity.object.card)
        } else {
            identity.card.activation(ability_index).source_zone() == Zone::Battlefield
                && identity.facts.is_creature()
        };
        self.creature_ability_activated(
            item.controller,
            creature,
            identity.object,
            item.semantic_stack_reference(),
        );
        if identity
            .card
            .activation(ability_index)
            .cost
            .loyalty
            .is_some()
            && !self
                .state
                .cast_rollback
                .as_ref()
                .is_some_and(|r| r.replay.is_some())
        {
            let observers: Vec<_> = self
                .state
                .activation_observers
                .as_ref()
                .or_rollback("activation observers")
                .iter()
                .filter(|&&id| self.on_battlefield(id))
                .map(|&id| self.object_view(id))
                .collect();
            for source in observers {
                for (index, ability) in source.trigger_templates() {
                    let triggered = match ability.condition.event() {
                        TriggerCondition::LoyaltyAbilityActivated => {
                            source.controller == item.controller
                        }
                        TriggerCondition::LoyaltyAbilityActivatedOfPlaneswalkerSubtype(subtype) => {
                            let object = identity.object;
                            source.controller == item.controller
                                && if self.on_battlefield(object.card)
                                    && self.object_ref(object.card) == object
                                {
                                    self.current_kinds(object.card) & 64 != 0
                                        && self.has_subtype(object.card, subtype)
                                } else {
                                    identity.facts.battlefield
                                        && identity.facts.kinds & 64 != 0
                                        && identity.facts.has_subtype(subtype)
                                }
                        }
                        TriggerCondition::LoyaltyAbilityActivatedRemoving(minimum) => {
                            source.controller == item.controller
                                && item.loyalty_counters_paid >= minimum
                        }
                        TriggerCondition::OpponentLoyaltyAbilityActivated => {
                            source.controller != item.controller
                        }
                        _ => false,
                    };
                    if triggered && self.queue_trigger(&source, index) {
                        let packet = self.state.pending_trigger_mut();
                        packet.refer_sources(item.semantic_stack_reference());
                        if ability.program.iter().any(|instruction| {
                            matches!(
                                instruction,
                                Instruction::CopyCapturedActivatedAbility
                                    | Instruction::CopyCapturedSpellOrActivatedAbility { .. }
                            )
                        }) {
                            packet.copy_event = Some(Box::new(CopyEvent {
                                spell: item.clone(),
                                amount: 1,
                            }));
                        }
                        if ability.condition.event()
                            == TriggerCondition::OpponentLoyaltyAbilityActivated
                        {
                            packet.event_player = Some(item.controller);
                        }
                    }
                }
            }
        }
    }
    pub(super) fn restore_retained_trigger_use(&mut self, item: &SpellView) {
        let StackKind::TriggeredAbility { ability } = item.kind else {
            return;
        };
        let Some(identity) = item.source else {
            return;
        };
        let definition = item.trigger_definition();
        let condition = definition.triggers()[usize::from(ability)].condition;
        let grant = item
            .attachment_trigger
            .as_deref()
            .filter(|grant| grant.granted);
        let static_origin = grant.and_then(|grant| grant.static_origin);
        if let Some(origin) = static_origin {
            self.remember_static_trigger_provider(origin.provider);
        }
        match condition.trigger_limit() {
            Some(TriggerLimit::Turn) => {
                let used = TriggerUse {
                    source: identity.object,
                    ability,
                    origin: item.source_ability_origin,
                    acquired_link_cohort: item.acquired_link_cohort,
                    grantor: grant.map(|grant| grant.grantor),
                    static_origin,
                    controller: None,
                    per_ability_optional: false,
                };
                if !self.state.triggered_this_turn.contains(&used) {
                    self.state.triggered_this_turn.push(used);
                }
            }
            Some(TriggerLimit::Incarnation) => {
                self.record_incarnation_trigger_use(IncarnationTriggerUse {
                    source: identity.object,
                    definition,
                    ability,
                    origin: item.source_ability_origin,
                    acquired_link_cohort: item.acquired_link_cohort,
                    static_origin,
                });
            }
            None => {}
        }
    }
}
