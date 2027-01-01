//! Noncombat damage using current source characteristics and distinct operands.
use super::*;
use crate::cards::{BattlefieldFilter, CreaturePowerDamageRecipients};
use ability_world::CharacteristicWorld as _;

fn power_damage_event(source: DamageSource, target: Target) -> DamageEvent {
    DamageEvent {
        preventable: true,
        source,
        target,
        amount: source.facts.power.max(0),
        combat: false,
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn amassed_army_damage(&mut self, army: ObjectRef) {
        if !self.on_battlefield(army.card) || self.object_ref(army.card) != army {
            return;
        }
        let source = self.damage_source(army.card);
        if source.facts.power <= 0 {
            return;
        }
        let query = self.characteristic_query();
        let events: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && query.kinds(id) & 1 != 0
                    && !query.subtypes(id).has(query.definition(id), "Army"))
                .then(|| power_damage_event(source, Target::Card(id)))
            })
            .collect();
        self.apply_damage_batch(&events);
    }

    pub(super) fn reflexive_fight(&mut self, item: &SpellView) {
        let Some(context) = &item.reflexive_subject else {
            return;
        };
        // Only the opponent is targeted. Construct operands after target validation;
        // the original creature is an exact captured reference, never a new target.
        let mut operands = item.clone();
        for target in &mut operands.targets {
            target.group = 1;
        }
        operands.targets.push(BoundTarget {
            target: Target::Card(context.object.card),
            object: Some(context.object),
            group: 0,
        });
        self.fight_targets(&operands, 0, 1);
    }

    pub(super) fn fight_targets(&mut self, item: &SpellView, source: u16, recipient: u16) {
        if let (Some(source), Some(recipient)) = (
            self.damage_permanent_target(item, source, 1),
            self.damage_permanent_target(item, recipient, 1),
        ) {
            self.fight_creatures(source, recipient);
        }
    }

    pub(super) fn exchange_toughness_damage(&mut self, item: &SpellView, first: u16, second: u16) {
        let (Some(a), Some(b)) = (
            self.damage_permanent_target(item, first, 1),
            self.damage_permanent_target(item, second, 1),
        ) else {
            return;
        };
        let hit = |source, target| DamageEvent {
            preventable: true,
            source: self.damage_source(source),
            target: Target::Card(target),
            amount: self.stats(source).toughness.max(0),
            combat: false,
        };
        self.apply_damage_batch(&[hit(a, b), hit(b, a)]);
    }

    pub(super) fn power_damage_with_trample(
        &mut self,
        item: &SpellView,
        source: u16,
        recipient: u16,
    ) {
        let (Some(source), Some(recipient)) = (
            self.damage_permanent_target(item, source, 1),
            self.damage_permanent_target(item, recipient, 1),
        ) else {
            return;
        };
        let dealer = self.damage_source(source);
        if dealer.keywords.contains(Keywords::TRAMPLE) {
            self.split_damage_at_lethal(
                dealer,
                self.object_ref(recipient),
                dealer.facts.power.max(0),
            );
        } else {
            self.apply_damage_batch(&[power_damage_event(dealer, Target::Card(recipient))]);
        }
    }
    pub(super) fn fight_for_excess(&mut self, item: &SpellView, source: u16, recipient: u16) {
        self.clear_tracked_excess_damage();
        let (Some(source), Some(recipient)) = (
            self.damage_permanent_target(item, source, 1),
            self.damage_permanent_target(item, recipient, 1),
        ) else {
            return;
        };
        self.track_excess_damage(self.damage_source(source), self.object_ref(recipient));
        self.fight_creatures(source, recipient);
    }
    fn damage_permanent_target(&self, item: &SpellView, group: u16, kinds: u16) -> Option<CardId> {
        item.targets.iter().find_map(|bound| {
            if bound.group == group
                && self.same_target_object(*bound)
                && let Target::Card(id) = bound.target
                && self.on_battlefield(id)
                && self.current_kinds(id) & kinds != 0
            {
                Some(id)
            } else {
                None
            }
        })
    }
    /// Target plans have already checked the recipient types. Use the surviving
    /// bindings, including players and battles, and freeze all hits before dealing any.
    pub(super) fn creature_power_damage(
        &mut self,
        item: &SpellView,
        sources: &[u16],
        recipients: CreaturePowerDamageRecipients,
        factor: u16,
    ) {
        let events = ability_evaluation::during_visit(self, || {
            self.creature_power_damage_events(item, sources, recipients, factor)
        });
        self.apply_damage_batch(&events);
    }

    fn creature_power_damage_events(
        &self,
        item: &SpellView,
        sources: &[u16],
        recipients: CreaturePowerDamageRecipients,
        factor: u16,
    ) -> Vec<DamageEvent> {
        use CreaturePowerDamageRecipients::*;
        if item.targets.is_empty() {
            return Vec::new();
        }
        let query = if item.targets.len() > 1 {
            self.characteristic_query().with_contributor_index()
        } else {
            self.characteristic_query()
        };
        let targets: Vec<_> = match recipients {
            AbilitySource => {
                let Some(source) = item.source.filter(|source| {
                    self.object_ref(source.id) == source.object
                        && self.can_receive_damage(source.id)
                }) else {
                    return Vec::new();
                };
                vec![Target::Card(source.id)]
            }
            OtherCreatures | OtherCreaturesAndOpponents => self
                .state
                .objects
                .iter()
                .enumerate()
                .filter(|&(id, object)| {
                    object.zone == Zone::Battlefield && query.kinds(id as CardId) & 1 != 0
                })
                .map(|(id, _)| Target::Card(id as CardId))
                .collect(),
            TargetGroup(group) | TargetGroupAndSelf(group) => item
                .targets
                .iter()
                .filter(|&&target| target.group == group && self.same_target_object(target))
                .map(|target| target.target)
                .collect(),
        };
        let mut events = Vec::new();
        for &bound in &item.targets {
            let Target::Card(id) = bound.target else {
                continue;
            };
            if !sources.contains(&bound.group)
                || !self.same_target_object(bound)
                || !self.on_battlefield(id)
                || query.kinds(id) & 1 == 0
            {
                continue;
            }
            // The previous instruction's damage and counters are already
            // committed. Sample all current powers before any of these hits.
            let source = event_objects::actor(&query.object_view(id));
            if source.facts.power <= 0 {
                continue;
            }
            let amount = source
                .facts
                .power
                .checked_mul(i128::from(factor))
                .capacity("damage representation exhausted");
            let include_self = matches!(recipients, TargetGroupAndSelf(_));
            let exclude_source = matches!(recipients, OtherCreatures | OtherCreaturesAndOpponents);
            let opponent = (recipients == OtherCreaturesAndOpponents)
                .then_some(Target::Player(item.controller.other()));
            for target in targets
                .iter()
                .copied()
                .chain(include_self.then_some(Target::Card(id)))
                .chain(opponent)
            {
                if !exclude_source || target != Target::Card(id) {
                    events.push(DamageEvent {
                        amount,
                        ..power_damage_event(source, target)
                    });
                }
            }
        }
        events
    }

    pub(super) fn group_power_damage_to_target(&mut self, item: &SpellView, sources: &[CardId]) {
        let Some(target) = self.single_permanent_subject(item, Subject::Targets) else {
            return;
        };
        let events = ability_evaluation::during_visit(self, || {
            let query = self.characteristic_query().with_contributor_index();
            sources
                .iter()
                .map(|&id| event_objects::actor(&query.object_view(id)))
                .filter(|source| source.facts.power > 0)
                .map(|source| power_damage_event(source, Target::Card(target)))
                .collect::<Vec<_>>()
        });
        self.apply_damage_batch(&events);
    }

    pub(super) fn permanents_deal_power_damage_to_themselves(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
    ) {
        let events: Vec<_> = self
            .battlefield_group(item, filters)
            .into_iter()
            .map(|id| power_damage_event(self.damage_source(id), Target::Card(id)))
            .filter(|event| event.amount > 0)
            .collect();
        self.apply_damage_batch(&events);
    }

    pub(super) fn permanents_deal_damage(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
        exclude_source: bool,
        fixed: Option<u16>,
        minimum_power: Option<i32>,
        players: Option<PlayerSet>,
    ) {
        let targets: Vec<_> = match players {
            Some(players) => self
                .program_players(players, item)
                .map(Target::Player)
                .collect(),
            None => item
                .targets
                .iter()
                .filter(|&&bound| self.same_target_object(bound))
                .map(|bound| bound.target)
                .collect(),
        };
        if targets.is_empty() {
            return;
        }
        let events: Vec<_> = self
            .battlefield_group(item, filters)
            .into_iter()
            .filter(|&id| {
                !exclude_source
                    || item
                        .source
                        .is_none_or(|source| source.object != self.object_ref(id))
            })
            .filter_map(|id| {
                let source = self.damage_source(id);
                let amount = fixed.map_or(source.facts.power, i128::from);
                (amount > 0
                    && minimum_power
                        .is_none_or(|minimum| source.facts.power >= i128::from(minimum)))
                .then_some((source, amount))
            })
            .flat_map(|(source, amount)| {
                targets.iter().map(move |&target| DamageEvent {
                    preventable: true,
                    source,
                    target,
                    amount,
                    combat: false,
                })
            })
            .collect();
        self.apply_damage_batch(&events);
    }
    /// Each operand must remain a legal target of the resolving item.
    pub(super) fn planeswalker_loyalty_damage(
        &mut self,
        item: &SpellView,
        source: u16,
        recipient: u16,
    ) {
        let (Some(source), Some(recipient)) = (
            self.damage_permanent_target(item, source, 64),
            self.damage_permanent_target(item, recipient, 1 | 64),
        ) else {
            return;
        };
        let amount = i128::from(self.counter_count(source, CounterKind::Loyalty));
        if amount == 0 {
            return;
        }
        self.apply_damage_batch(&[DamageEvent {
            source: self.damage_source(source),
            target: Target::Card(recipient),
            amount,
            combat: false,
            preventable: true,
        }]);
    }
    pub(super) fn source_and_event_fighters(&self, item: &SpellView) -> Option<(CardId, CardId)> {
        let source = item.source?.object;
        let other = item.event_object.as_ref()?.object;
        [source, other]
            .into_iter()
            .all(|object| {
                self.on_battlefield(object.card)
                    && self.object_ref(object.card) == object
                    && self.is_creature(object.card)
            })
            .then_some((source.card, other.card))
    }
    pub(super) fn fight_event_creature(&mut self, item: &SpellView) {
        if let Some((source, other)) = self.source_and_event_fighters(item) {
            self.fight_creatures(source, other);
        }
    }
    pub(super) fn fight_event_creature_with_target(&mut self, item: &SpellView, group: u16) {
        if let Some(event) = item.event_object.as_ref()
            && self.on_battlefield(event.object.card)
            && self.object_ref(event.object.card) == event.object
            && self.is_creature(event.object.card)
            && let Some(target) = self.damage_permanent_target(item, group, 1)
        {
            self.fight_creatures(event.object.card, target);
        }
    }

    pub(super) fn source_fight(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        if !self.on_battlefield(source.id)
            || self.object_ref(source.id) != source.object
            || self.current_kinds(source.id) & 1 == 0
        {
            return;
        }
        let target = item.targets.iter().find_map(|bound| {
            if self.same_target_object(*bound)
                && let Target::Card(id) = bound.target
                && self.on_battlefield(id)
                && self.current_kinds(id) & 1 != 0
            {
                Some(id)
            } else {
                None
            }
        });
        if let Some(target) = target {
            self.fight_creatures(source.id, target);
        }
    }
    pub(super) fn attached_fighters(&self, item: &SpellView) -> Option<(CardId, CardId)> {
        let source = self
            .attached_subject(item)
            .filter(|&id| self.is_creature(id))?;
        let target = item.targets.iter().find_map(|bound| {
            if self.same_target_object(*bound)
                && let Target::Card(id) = bound.target
                && self.on_battlefield(id)
                && self.is_creature(id)
            {
                Some(id)
            } else {
                None
            }
        })?;
        Some((source, target))
    }

    pub(super) fn attached_fight(&mut self, item: &SpellView) {
        if let Some((source, target)) = self.attached_fighters(item) {
            self.fight_creatures(source, target);
        }
    }
    fn fight_creatures(&mut self, source: CardId, recipient: CardId) {
        // The fight is an event even if the ensuing damage is zero or prevented.
        // Capture the fighters now, before damage and state-based actions.
        self.queue_fight_triggers(source, recipient);
        let mut hit = power_damage_event(self.damage_source(source), Target::Card(recipient));
        if source == recipient {
            hit.amount = hit
                .amount
                .checked_mul(2)
                .capacity("damage representation exhausted");
            self.apply_damage_batch(&[hit]);
        } else {
            let return_hit =
                power_damage_event(self.damage_source(recipient), Target::Card(source));
            self.apply_damage_batch(&[hit, return_hit]);
        }
    }

    fn queue_fight_triggers(&mut self, source: CardId, recipient: CardId) {
        let Some(roles) = &self.state.roles else {
            return;
        };
        let observers = roles.fight_sources.as_slice();
        if observers.is_empty() {
            return;
        }
        let source_controller = self.state.objects[source as usize].controller;
        let recipient_controller = self.state.objects[recipient as usize].controller;
        let observers = ability_evaluation::during_visit(self, || {
            let query = self.characteristic_query();
            observers
                .iter()
                .copied()
                .filter(|&id| {
                    let permanent = &self.state.objects[id as usize];
                    permanent.zone == Zone::Battlefield
                        && (permanent.controller == source_controller
                            || permanent.controller == recipient_controller)
                })
                .map(|id| query.object_view(id))
                .collect::<Vec<_>>()
        });
        for (fighter, controller) in std::iter::once((source, source_controller))
            .chain((source != recipient).then_some((recipient, recipient_controller)))
        {
            let object = self.object_ref(fighter);
            for observer in observers
                .iter()
                .filter(|observer| observer.controller == controller)
            {
                for (index, ability) in observer.trigger_templates() {
                    if ability.condition.event() == TriggerCondition::ControlledCreatureFights
                        && self.queue_trigger(observer, index)
                    {
                        self.state
                            .pending_trigger_mut()
                            .set_event_object(EventObjectView {
                                object,
                                facts: EventObjectFacts::Identity,
                                semantic_objects: None,
                                conniver_creature: None,
                                subtype_lki: None,
                            });
                    }
                }
            }
        }
    }
}
