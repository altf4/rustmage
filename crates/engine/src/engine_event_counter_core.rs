//! Exact public damage facts and state-trigger latching derive from owned packets.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CreatureDamageHistoryView {
    pub source: ObjectRef,
    pub recipient: ObjectRef,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct PermanentDamageHistoryView {
    pub source: ObjectRef,
    pub recipient: ObjectRef,
    pub amount: u128,
    /// Seats that controlled this exact source when it dealt damage to this recipient.
    pub source_controllers: u8,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct PlayerDamageHistoryView {
    pub source: ObjectRef,
    pub recipient: Player,
    pub amount: u128,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn add_player_damage(
    rows: &mut Vec<PlayerDamageHistoryView>,
    source: ObjectRef,
    player: Player,
    amount: u128,
) {
    match rows.binary_search_by_key(&(source, player), |row| (row.source, row.recipient)) {
        Ok(i) => {
            rows[i].amount = rows[i]
                .amount
                .checked_add(amount)
                .capacity("player damage history exhausted")
        }
        Err(i) => rows.insert(
            i,
            PlayerDamageHistoryView {
                source,
                recipient: player,
                amount,
            },
        ),
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct PermanentDamageRecord {
    pub(super) view: PermanentDamageHistoryView,
    /// The existing dealt-damage-to-a-creature predicate checks the type at the event.
    pub(super) was_creature: bool,
    noncombat: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum CombatDamageRecipient {
    Player(Player),
    Battle(ObjectRef),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn controlled_spell_damage_triggers(&mut self, events: &[DamageEvent]) {
        let condition = TriggerCondition::ControlledSpellDealsDamage;
        if !self
            .state
            .damage_sources
            .iter()
            .any(|&id| self.has_trigger(id, |a| a.condition.event() == condition))
        {
            return;
        }
        let dealers: Vec<_> = self
            .state
            .stack
            .iter()
            .chain(
                self.state
                    .resolving
                    .iter()
                    .map(|resolution| &resolution.item),
            )
            .filter(|spell| spell.kind == StackKind::Spell)
            .filter_map(|spell| {
                let source = spell.source?;
                events
                    .iter()
                    .any(|event| event.amount > 0 && event.source.reference == source.object)
                    .then_some((spell.controller, source.object))
            })
            .collect();
        if dealers.is_empty() {
            return;
        }
        for (observer, grant) in self.indexed_trigger_sources(&self.state.damage_sources) {
            for (index, ability) in observer.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() == condition {
                    for &(controller, dealer) in &dealers {
                        if observer.controller == controller
                            && self.queue_trigger_from(&observer, index, grant.map(Box::new))
                        {
                            self.state
                                .pending_triggers
                                .last_mut()
                                .unwrap()
                                .refer_objects([dealer]);
                        }
                    }
                }
            }
        }
    }

    pub(super) fn controlled_spell_player_or_battle_damage_triggers(
        &mut self,
        events: &[DamageEvent],
    ) {
        if self.state.damage_sources.is_empty() {
            return;
        }
        let Some(spell) = self
            .state
            .resolving
            .as_ref()
            .map(|resolution| &resolution.item)
            .filter(|item| item.kind == StackKind::Spell)
        else {
            return;
        };
        let Some(source) = spell
            .source
            .filter(|source| source.facts.kinds & (4 | 8) != 0)
        else {
            return;
        };
        let spell_id = spell.id;
        let controller = spell.controller;
        let mut hits = std::collections::BTreeMap::<_, u128>::new();
        for event in events.iter().filter(|event| {
            !event.combat && event.amount > 0 && event.source.reference == source.object
        }) {
            let Some(recipient) = self.combat_damage_recipient(event.target) else {
                continue;
            };
            if recipient == CombatDamageRecipient::Player(controller) {
                continue;
            }
            let amount = hits.entry(recipient).or_default();
            *amount = amount
                .checked_add(event.amount as u128)
                .capacity("spell damage amount exhausted");
        }
        if hits.is_empty() {
            return;
        }
        let condition = TriggerCondition::ControlledInstantSorceryDamagesOpponentOrBattle;
        for (observer, grant) in self.indexed_trigger_sources(&self.state.damage_sources) {
            if observer.controller != controller {
                continue;
            }
            for (index, ability) in observer.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() != condition {
                    continue;
                }
                for (&recipient, &amount) in &hits {
                    if !self.queue_trigger_from(&observer, index, grant.map(Box::new)) {
                        continue;
                    }
                    let packet = self.state.pending_triggers.last_mut().unwrap();
                    packet.refer_sources([DamageSourceRef::StackObject {
                        stack_object: spell_id,
                    }]);
                    match recipient {
                        CombatDamageRecipient::Player(player) => {
                            packet.event_player = Some(player);
                            packet.damage_event = Some(DamageTriggerView {
                                dealer: Some(source.object),
                                player,
                                amount,
                                combat: false,
                            });
                        }
                        CombatDamageRecipient::Battle(object) => {
                            packet.set_event_object(EventObjectView {
                                object,
                                facts: EventObjectFacts::DamageDealt { amount },
                                semantic_objects: None,
                                conniver_creature: None,
                                subtype_lki: None,
                            })
                        }
                    }
                }
            }
        }
    }

    fn combat_damage_recipient(&self, target: Target) -> Option<CombatDamageRecipient> {
        match target {
            Target::Player(player) => Some(CombatDamageRecipient::Player(player)),
            Target::Card(id)
                if self.on_battlefield(id)
                    && self.current_kinds(id) & crate::cards::BATTLE_KIND != 0 =>
            {
                Some(CombatDamageRecipient::Battle(self.object_ref(id)))
            }
            _ => None,
        }
    }

    pub(super) fn took_noncombat_damage_this_turn(&self, object: ObjectRef) -> bool {
        self.state
            .permanent_damage_history
            .as_ref()
            .is_some_and(|rows| {
                rows.iter()
                    .any(|row| row.view.recipient == object && row.noncombat)
            })
    }

    pub(super) fn damage_received_this_turn(&self, object: ObjectRef) -> u128 {
        self.state
            .permanent_damage_history
            .as_ref()
            .into_iter()
            .flat_map(|rows| rows.iter())
            .filter(|row| row.view.recipient == object)
            .fold(0, |total, row| {
                total
                    .checked_add(row.view.amount)
                    .capacity("permanent damage amount exhausted")
            })
    }

    pub(super) fn source_combat_damage_player_or_battle_triggers(
        &mut self,
        events: &[DamageEvent],
    ) {
        let qualifies = |event: &DamageEvent| {
            event.combat
                && event.amount > 0
                && event.source.facts.battlefield
                && event.source.facts.is_creature()
        };
        if !events.iter().any(qualifies) {
            return;
        }
        let condition = TriggerCondition::SourceCombatDamagePlayerOrBattle;
        let grants: Vec<_> = self
            .state
            .temporary_abilities
            .iter()
            .flat_map(|rows| rows.iter().copied())
            .filter(|grant| {
                (grant.permanent || grant.expires_turn == self.state.turn)
                    && grant.granting_card.triggers()[usize::from(grant.ability)]
                        .condition
                        .event()
                        == condition
            })
            .collect();
        let mut hits = std::collections::BTreeMap::<_, u128>::new();
        for event in events.iter().filter(|event| qualifies(event)) {
            let dealer = event.source.reference;
            if !self.on_battlefield(dealer.card)
                || self.object_ref(dealer.card) != dealer
                || !(self.has_trigger(dealer.card, |ability| {
                    !ability.condition.is_granted() && ability.condition.event() == condition
                }) || grants.iter().any(|grant| grant.recipient == dealer))
            {
                continue;
            }
            // CR120.4b: the actual recipient is observed after prevention and
            // before removing defense counters or applying other damage results.
            let Some(recipient) = self.combat_damage_recipient(event.target) else {
                continue;
            };
            let amount = hits.entry((dealer, recipient)).or_default();
            *amount = amount
                .checked_add(event.amount as u128)
                .capacity("combat damage amount exhausted");
        }
        for ((dealer, recipient), amount) in hits {
            let source = self.object_view(dealer.card);
            let receipt = CreatureCombatEventView { dealer, amount };
            for (index, ability) in source.trigger_templates() {
                if !ability.condition.is_granted() && ability.condition.event() == condition {
                    self.queue_combat_damage_recipient(&source, index, None, recipient, receipt);
                }
            }
            for grant in grants
                .iter()
                .copied()
                .filter(|grant| grant.recipient == dealer)
            {
                if source.grant_available(
                    grant.grantor,
                    grant.granting_card,
                    grant.ability,
                    Some(grant.timestamp),
                ) {
                    self.queue_combat_damage_recipient(
                        &source,
                        usize::from(grant.ability),
                        Some(Box::new(grant.context())),
                        recipient,
                        receipt,
                    );
                }
            }
        }
    }

    pub(super) fn attached_combat_damage_player_or_battle_triggers(
        &mut self,
        events: &[DamageEvent],
    ) {
        if !events.iter().any(|event| event.combat && event.amount > 0) {
            return;
        }
        let condition = TriggerCondition::AttachedDealtCombatDamageToPlayerOrBattle;
        let observes = |ability: &crate::cards::TriggeredAbility| {
            !ability.condition.is_granted() && ability.condition.event() == condition
        };
        let observers: Vec<_> = self
            .state
            .damage_sources
            .iter()
            .copied()
            .filter_map(|id| {
                let bearer = self.state.objects[id as usize].attached_to?;
                (self.on_battlefield(id)
                    && self.on_battlefield(bearer.card)
                    && self.object_ref(bearer.card) == bearer
                    && self.has_trigger(id, observes))
                .then_some((id, bearer))
            })
            .collect();
        for (id, dealer) in observers {
            let mut hits = std::collections::BTreeMap::<_, u128>::new();
            for event in events.iter().filter(|event| {
                event.combat
                    && event.amount > 0
                    && event.source.reference == dealer
                    && event.source.facts.battlefield
                    && event.source.facts.is_creature()
            }) {
                let Some(recipient) = self.combat_damage_recipient(event.target) else {
                    continue;
                };
                let amount = hits.entry(recipient).or_default();
                *amount = amount
                    .checked_add(event.amount as u128)
                    .capacity("equipped combat damage exhausted");
            }
            if hits.is_empty() {
                continue;
            }
            let source = self.object_view(id);
            for (index, ability) in source.trigger_templates() {
                if observes(ability) {
                    for (&recipient, &amount) in &hits {
                        let receipt = CreatureCombatEventView { dealer, amount };
                        self.queue_combat_damage_recipient(
                            &source, index, None, recipient, receipt,
                        );
                    }
                }
            }
        }
    }

    pub(super) fn controlled_combat_damage_cohort_triggers(&mut self, events: &[DamageEvent]) {
        if !events.iter().any(|event| event.combat) {
            return;
        }
        let observers: Vec<_> = self
            .state
            .damage_sources
            .iter()
            .copied()
            .filter(|&id| {
                let provider = &self.state.objects[id as usize];
                (self.on_battlefield(id)
                    || provider.zone == Zone::Command && provider.card.is_emblem())
                    && self.has_trigger(id, |ability| {
                        matches!(
                            ability.condition.event(),
                            TriggerCondition::ControlledCombatDamageCohort(_)
                                | TriggerCondition::ControlledCreatureCombatDamagePlayerCohort
                                | TriggerCondition::ControlledCreatureCombatDamageOpponentCohort
                                | TriggerCondition::ControlledSubtypeCombatDamagePlayerCohort(_)
                                | TriggerCondition::ControlledSubtypeCombatDamagePlayerPerSource(_)
                        )
                    })
            })
            .collect();
        if observers.is_empty() {
            return;
        }
        let hits: Vec<_> = events
            .iter()
            .filter(|event| {
                event.combat
                    && event.amount > 0
                    && event.source.facts.battlefield
                    && event.source.facts.is_creature()
            })
            .filter_map(|event| {
                self.combat_damage_recipient(event.target)
                    .map(|recipient| (recipient, event))
            })
            .collect();
        if hits.is_empty() {
            return;
        }
        for id in observers {
            let source = self.object_view(id);
            for (index, ability) in source.trigger_templates() {
                let condition = ability.condition.event();
                if !matches!(
                    condition,
                    TriggerCondition::ControlledCombatDamageCohort(_)
                        | TriggerCondition::ControlledCreatureCombatDamagePlayerCohort
                        | TriggerCondition::ControlledCreatureCombatDamageOpponentCohort
                        | TriggerCondition::ControlledSubtypeCombatDamagePlayerCohort(_)
                        | TriggerCondition::ControlledSubtypeCombatDamagePlayerPerSource(_)
                ) {
                    continue;
                }
                let mut cohorts = std::collections::BTreeMap::<_, (u128, Vec<_>)>::new();
                for &(recipient, event) in &hits {
                    let player_hit = matches!(recipient, CombatDamageRecipient::Player(_));
                    let qualifies = match condition {
                        TriggerCondition::ControlledCreatureCombatDamageOpponentCohort => {
                            recipient == CombatDamageRecipient::Player(source.controller.other())
                        }
                        TriggerCondition::ControlledCombatDamageCohort(subtype) => {
                            event.source.facts.has_subtype(subtype)
                        }
                        TriggerCondition::ControlledSubtypeCombatDamagePlayerCohort(subtypes)
                        | TriggerCondition::ControlledSubtypeCombatDamagePlayerPerSource(
                            subtypes,
                        ) => {
                            player_hit
                                && subtypes
                                    .iter()
                                    .any(|subtype| event.source.facts.has_subtype(subtype))
                        }
                        _ => player_hit,
                    };
                    if event.source.controller == source.controller && qualifies {
                        let dealer = matches!(
                            condition,
                            TriggerCondition::ControlledSubtypeCombatDamagePlayerPerSource(_)
                        )
                        .then_some(event.source.reference);
                        let (amount, contributors) =
                            cohorts.entry((recipient, dealer)).or_default();
                        *amount = amount
                            .checked_add(event.amount as u128)
                            .capacity("combat damage amount exhausted");
                        contributors.push(event.source.reference);
                    }
                }
                for ((recipient, dealer), (amount, contributors)) in cohorts {
                    if !self.queue_trigger(&source, index) {
                        continue;
                    }
                    let packet = self.state.pending_triggers.last_mut().unwrap();
                    packet.refer_objects(contributors);
                    let battle = match recipient {
                        CombatDamageRecipient::Player(player) => {
                            packet.event_player = Some(player);
                            packet.damage_event = Some(DamageTriggerView {
                                dealer,
                                player,
                                amount,
                                combat: true,
                            });
                            None
                        }
                        CombatDamageRecipient::Battle(battle) => Some(battle),
                    };
                    packet.event_object.as_mut().unwrap().facts =
                        EventObjectFacts::CombatDamageCohort { battle, amount };
                }
            }
        }
    }

    fn queue_combat_damage_recipient(
        &mut self,
        source: &ObjectView,
        index: usize,
        grant: Option<Box<AttachmentTriggerView>>,
        recipient: CombatDamageRecipient,
        receipt: CreatureCombatEventView,
    ) {
        if !self.queue_trigger_from(source, index, grant) {
            return;
        }
        let trigger = self.state.pending_triggers.last_mut().unwrap();
        trigger.creature_combat_event = Some(Box::new(receipt));
        match recipient {
            CombatDamageRecipient::Player(player) => {
                trigger.event_player = Some(player);
                trigger.damage_event = Some(DamageTriggerView {
                    dealer: Some(receipt.dealer),
                    player,
                    amount: receipt.amount,
                    combat: true,
                });
            }
            CombatDamageRecipient::Battle(object) => {
                trigger.set_event_object(EventObjectView {
                    object,
                    facts: EventObjectFacts::Controller(
                        self.state.objects[object.card as usize].controller,
                    ),
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                });
            }
        }
    }

    pub(super) fn record_permanent_damage(
        &mut self,
        view: PermanentDamageHistoryView,
        was_creature: bool,
        noncombat: bool,
    ) {
        let rows = self
            .state
            .permanent_damage_history
            .get_or_insert_with(|| Vec::new().into());
        if let Some(index) = rows
            .iter()
            .position(|row| row.view.source == view.source && row.view.recipient == view.recipient)
        {
            let row = &mut rows[index];
            row.view.amount = row
                .view
                .amount
                .checked_add(view.amount)
                .capacity("permanent damage amount exhausted");
            row.view.source_controllers |= view.source_controllers;
            row.was_creature |= was_creature;
            row.noncombat |= noncombat;
        } else {
            rows.push(PermanentDamageRecord {
                view,
                was_creature,
                noncombat,
            });
        }
    }

    pub(super) fn creature_damage_events(&mut self, events: &[DamageEvent]) {
        self.combat_turn_callback_events(events);
        self.controlled_combat_damage_triggers(events);
        let sources = self.state.damage_sources.clone();
        for id in sources {
            let source = self.object_view(id);
            let Some(recipient) = source.attached_to else {
                continue;
            };
            if !self.on_battlefield(recipient.card)
                || self.object_ref(recipient.card) != recipient
                || !self.is_creature(recipient.card)
            {
                continue;
            }
            let mut amount = 0u128;
            let mut by_player = [0u128; 2];
            for event in events.iter().filter(|event| {
                event.amount > 0 && event.combat && event.source.reference == recipient
            }) {
                amount = amount
                    .checked_add(event.amount as u128)
                    .capacity("equipped combat damage exhausted");
                if let Target::Player(player) = event.target {
                    let dealt = &mut by_player[player.index()];
                    *dealt = dealt
                        .checked_add(event.amount as u128)
                        .capacity("equipped combat damage to player exhausted");
                }
            }
            if amount == 0 {
                continue;
            }
            for (index, ability) in source.trigger_templates() {
                let event = ability.condition.event();
                if event == TriggerCondition::SourceDealtCombatDamage
                    && ability.condition.is_granted()
                    && let Some((wearer, grant)) = self.attachment_trigger_source(&source, index)
                {
                    self.queue_trigger_from(&wearer, index, Some(Box::new(grant)));
                    continue;
                }
                let amounts = match event {
                    TriggerCondition::AttachedDealtCombatDamage => [amount, 0],
                    TriggerCondition::AttachedDealtCombatDamageToPlayer => by_player,
                    _ => continue,
                };
                for dealt in amounts.into_iter().filter(|&dealt| dealt > 0) {
                    if !self.queue_trigger(&source, index) {
                        continue;
                    }
                    let trigger = self.state.pending_triggers.last_mut().unwrap();
                    trigger.refer_objects([recipient]);
                    if event == TriggerCondition::AttachedDealtCombatDamageToPlayer
                        || ability.program.iter().any(|instruction| {
                            matches!(
                                instruction,
                                Instruction::PutCountersScaled {
                                    amount: AmountValue::CreatureCombatDamageAmount,
                                    ..
                                }
                            )
                        })
                    {
                        trigger.creature_combat_event = Some(Box::new(CreatureCombatEventView {
                            dealer: recipient,
                            amount: dealt,
                        }));
                    }
                }
            }
        }

        // Each individual granted ability triggers once per simultaneous damage
        // batch, including damage to creatures; multiple grants stay independent.
        let grants: Vec<_> = self
            .state
            .temporary_abilities
            .as_ref()
            .map_or(&[][..], |rows| rows.as_slice())
            .iter()
            .copied()
            .filter(|grant| {
                (grant.permanent || grant.expires_turn == self.state.turn)
                    && self.on_battlefield(grant.recipient.card)
                    && self.object_ref(grant.recipient.card) == grant.recipient
                    && grant.granting_card.triggers()[usize::from(grant.ability)]
                        .condition
                        .event()
                        .is_growth_damage_event()
                    && events.iter().any(|event| {
                        event.amount > 0
                            && event.combat
                            && event.source.reference == grant.recipient
                    })
            })
            .collect();
        for grant in grants {
            let source = self.object_view(grant.recipient.card);
            if !source.grant_available(
                grant.grantor,
                grant.granting_card,
                grant.ability,
                Some(grant.timestamp),
            ) {
                continue;
            }
            let context = AttachmentTriggerView {
                grantor: grant.grantor,
                granting_card: grant.granting_card,
                recipient: grant.recipient,
                defender: None,
                granted: true,
                origin: grant.origin,
            };
            let event = grant.granting_card.triggers()[usize::from(grant.ability)]
                .condition
                .event();
            if event == TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker {
                let hits: std::collections::BTreeSet<_> = events
                    .iter()
                    .filter(|event| {
                        event.amount > 0
                            && event.combat
                            && event.source.reference == grant.recipient
                            && self.is_player_or_planeswalker_damage(event)
                    })
                    .map(|event| event.target)
                    .collect();
                for _ in hits {
                    self.queue_trigger_from(
                        &source,
                        usize::from(grant.ability),
                        Some(Box::new(context)),
                    );
                }
            } else if let TriggerCondition::PlayerDamaged { .. } = event {
                let mut hits = std::collections::BTreeMap::<Player, u128>::new();
                for e in events {
                    if e.amount > 0
                        && e.combat
                        && e.source.reference == grant.recipient
                        && let Target::Player(player) = e.target
                    {
                        let n = hits.entry(player).or_default();
                        *n = n
                            .checked_add(e.amount as u128)
                            .capacity("damage amount exhausted");
                    }
                }
                for (player, amount) in hits {
                    if self.queue_trigger_from(
                        &source,
                        usize::from(grant.ability),
                        Some(Box::new(context)),
                    ) {
                        self.state.pending_triggers.last_mut().unwrap().damage_event =
                            Some(DamageTriggerView {
                                dealer: Some(grant.recipient),
                                player,
                                amount,
                                combat: true,
                            });
                    }
                }
            } else {
                self.queue_trigger_from(
                    &source,
                    usize::from(grant.ability),
                    Some(Box::new(context)),
                );
            }
        }
    }

    fn state_condition_met(&self, id: CardId, condition: TriggerCondition) -> bool {
        match condition {
            TriggerCondition::StateCounterAtLeast { kind, minimum } => {
                self.counter_count(id, kind) >= minimum
            }
            TriggerCondition::StateControllerLacksLegendarySubtype(subtype) => {
                let controller = self.state.objects[id as usize].controller;
                !self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .any(|(index, object)| {
                        let candidate = index as CardId;
                        object.zone == Zone::Battlefield
                            && object.controller == controller
                            && self.has_subtype(candidate, subtype)
                            && ability_world::CharacteristicWorld::legendary(self, candidate)
                    })
            }
            _ => false,
        }
    }

    fn state_ability_pending(&self, matches: impl Fn(&SpellView) -> bool) -> bool {
        self.state
            .pending_triggers
            .iter()
            .chain(&self.state.ordering_triggers)
            .chain(&self.state.stack)
            .any(&matches)
            || self
                .state
                .announcing
                .as_ref()
                .is_some_and(|a| matches(&a.item))
            || self
                .state
                .resolving
                .as_ref()
                .is_some_and(|r| matches(&r.item))
    }

    fn queue_granted_state_triggers(&mut self) {
        let Some(grants) = &self.state.temporary_abilities else {
            return;
        };
        let active: Vec<_> = grants
            .iter()
            .copied()
            .filter(|grant| {
                let holder = grant.recipient;
                let condition = grant.granting_card.triggers()[usize::from(grant.ability)]
                    .condition
                    .event();
                (grant.permanent || grant.expires_turn == self.state.turn)
                    && self.on_battlefield(holder.card)
                    && self.object_ref(holder.card) == holder
                    && self.state_condition_met(holder.card, condition)
            })
            .collect();
        for grant in active {
            let source = self.object_view(grant.recipient.card);
            if source.grant_available(
                grant.grantor,
                grant.granting_card,
                grant.ability,
                Some(grant.timestamp),
            ) && !self.state_ability_pending(|item| {
                !item.is_copy
                    && item.kind
                        == (StackKind::TriggeredAbility {
                            ability: grant.ability,
                        })
                    && item.attachment_trigger.as_deref() == Some(&grant.context())
            }) {
                self.queue_trigger_from(
                    &source,
                    usize::from(grant.ability),
                    Some(Box::new(grant.context())),
                );
            }
        }
    }

    pub(super) fn queue_state_triggers(&mut self) {
        self.queue_granted_state_triggers();
        // The sparse observer index covers printed and borrowed state conditions. Each is latched
        // while its exact ability is pending, announcing, stacked or resolving.
        let sources: Vec<_> = self
            .state
            .counter_sources
            .iter()
            .copied()
            .filter(|&id| {
                let object = &self.state.objects[id as usize];
                object.zone == Zone::Battlefield
                    && self.has_trigger(id, |ability| {
                        !ability.condition.is_granted()
                            && self.state_condition_met(id, ability.condition.event())
                    })
            })
            .map(|id| self.object_view(id))
            .collect();
        for source in sources {
            let origin = source
                .temporary_copy
                .as_ref()
                .map(|copy| copy.active_origin);
            for (index, ability) in source.trigger_templates() {
                if ability.condition.is_granted()
                    || !self.state_condition_met(source.reference.card, ability.condition.event())
                {
                    continue;
                }
                let first_acquired = granted_abilities::ACQUIRED_TRIGGER_INDEX;
                let cohort = (index >= first_acquired)
                    .then(|| source.acquired_triggers.as_ref().unwrap().cohort);
                let slot = u16::try_from(index % first_acquired).expect("trigger slot");
                let matches = |item: &SpellView| {
                    !item.is_copy
                        && item.source_ability_origin == origin
                        && item.acquired_link_cohort == cohort
                        && item.source.is_some_and(|identity| {
                            identity.object == source.reference && identity.card == source.card
                        })
                        && item.kind == (StackKind::TriggeredAbility { ability: slot })
                };
                if !self.state_ability_pending(matches) {
                    self.queue_trigger(&source, index);
                }
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn is_original_state_trigger(&self) -> bool {
        !self.is_copy
            && matches!(self.kind, StackKind::TriggeredAbility { ability }
            if self.trigger_definition().triggers().get(usize::from(ability))
                .is_some_and(|trigger| matches!(
                    trigger.condition.event(), TriggerCondition::StateCounterAtLeast { .. } | TriggerCondition::StateControllerLacksLegendarySubtype(_)
                )))
    }
}
