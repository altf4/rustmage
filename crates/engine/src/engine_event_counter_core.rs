//! Exact public damage facts and state-trigger latching derive from owned packets.
use super::*;
use crate::cards::{BATTLE_KIND, DamageHistorySource, PLANESWALKER_KIND};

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
    /// The source's controller and characteristics are evaluated together at each hit.
    #[serde(skip_serializing_if = "is_zero_u8")]
    pub spell_controllers: u8,
    #[serde(skip_serializing_if = "is_zero_u8")]
    pub giant_controllers: u8,
    #[serde(skip_serializing_if = "is_zero_u8")]
    pub wizard_controllers: u8,
}

impl PermanentDamageHistoryView {
    pub(super) fn from_hit(hit: PermanentDamageResult, event: &DamageEvent) -> Self {
        let seat = 1 << event.source.controller.index();
        let facts = event.source.facts;
        Self {
            source: event.source.reference,
            recipient: hit.recipient,
            amount: event.amount.unsigned_abs(),
            source_controllers: seat,
            spell_controllers: if facts.spell { seat } else { 0 },
            giant_controllers: if facts.battlefield && facts.has_subtype("Giant") {
                seat
            } else {
                0
            },
            wizard_controllers: if facts.battlefield && facts.has_subtype("Wizard") {
                seat
            } else {
                0
            },
        }
    }

    pub(super) fn has_contributor(
        &self,
        controller: Player,
        kinds: &[DamageHistorySource],
    ) -> bool {
        let seat = 1 << controller.index();
        kinds.iter().any(|kind| {
            let controllers = match kind {
                DamageHistorySource::Spell => self.spell_controllers,
                DamageHistorySource::Giant => self.giant_controllers,
                DamageHistorySource::Wizard => self.wizard_controllers,
            };
            seat & controllers != 0
        })
    }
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
pub(super) enum DamageRecipient {
    Player(Player),
    Permanent(ObjectRef),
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
                            self.state.pending_trigger_mut().refer_objects([dealer]);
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
            let Some(recipient) = self.damage_recipient(event.target, BATTLE_KIND) else {
                continue;
            };
            if recipient == DamageRecipient::Player(controller) {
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
                    let packet = self.state.pending_trigger_mut();
                    packet.refer_sources([DamageSourceRef::StackObject {
                        stack_object: spell_id,
                    }]);
                    match recipient {
                        DamageRecipient::Player(player) => {
                            packet.event_player = Some(player);
                            packet.damage_event = Some(DamageTriggerView {
                                dealer: Some(source.object),
                                player,
                                amount,
                                combat: false,
                            });
                        }
                        DamageRecipient::Permanent(object) => {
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

    pub(super) fn damage_recipient(
        &self,
        target: Target,
        permanent_kinds: u16,
    ) -> Option<DamageRecipient> {
        match target {
            Target::Player(player) => Some(DamageRecipient::Player(player)),
            Target::Card(id)
                if self.on_battlefield(id) && self.current_kinds(id) & permanent_kinds != 0 =>
            {
                Some(DamageRecipient::Permanent(self.object_ref(id)))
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

    pub(super) fn source_combat_damage_recipient_triggers(&mut self, events: &[DamageEvent]) {
        let qualifies = |event: &DamageEvent| {
            event.combat
                && event.amount > 0
                && event.source.facts.battlefield
                && event.source.facts.is_creature()
        };
        if !events.iter().any(qualifies) {
            return;
        }
        let observed_kinds = |condition: TriggerCondition| match condition.event() {
            TriggerCondition::SourceCombatDamageToPlayer => Some((true, 0)),
            TriggerCondition::SourceCombatDamagePlayerOrBattle => Some((true, BATTLE_KIND)),
            TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker => {
                Some((true, PLANESWALKER_KIND))
            }
            TriggerCondition::SourceDealtCombatDamageToCreature => Some((false, 1)),
            _ => None,
        };
        let grants: Vec<_> = self
            .state
            .temporary_abilities
            .iter()
            .flat_map(|rows| rows.iter().copied())
            .filter(|grant| {
                (grant.permanent || grant.expires_turn == self.state.turn)
                    && observed_kinds(
                        grant.granting_card.triggers()[usize::from(grant.ability)].condition,
                    )
                    .is_some()
            })
            .collect();
        let mut hits = std::collections::BTreeMap::<_, u128>::new();
        for event in events.iter().filter(|event| qualifies(event)) {
            let dealer = event.source.reference;
            if !self.on_battlefield(dealer.card)
                || self.object_ref(dealer.card) != dealer
                || !(self.has_trigger(dealer.card, |ability| {
                    !ability.condition.is_granted() && observed_kinds(ability.condition).is_some()
                }) || grants.iter().any(|grant| grant.recipient == dealer))
            {
                continue;
            }
            // CR120.4b: the actual recipient is observed after prevention and
            // before removing defense or loyalty counters or applying other results.
            let Some(recipient) =
                self.damage_recipient(event.target, 1 | BATTLE_KIND | PLANESWALKER_KIND)
            else {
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
            let recipient_kinds = match recipient {
                DamageRecipient::Player(_) => None,
                DamageRecipient::Permanent(object) => Some(self.current_kinds(object.card)),
            };
            let accepts = |condition| {
                observed_kinds(condition).is_some_and(|(players, observed)| {
                    recipient_kinds.map_or(players, |kinds| kinds & observed != 0)
                })
            };
            for (index, ability) in source.trigger_templates() {
                if !ability.condition.is_granted() && accepts(ability.condition) {
                    self.queue_combat_damage_recipient(&source, index, None, recipient, receipt);
                }
            }
            for grant in grants.iter().copied().filter(|grant| {
                grant.recipient == dealer
                    && accepts(grant.granting_card.triggers()[usize::from(grant.ability)].condition)
            }) {
                if source.grant_available(
                    grant.grantor,
                    grant.granting_card,
                    grant.ability,
                    Some(grant.timestamp),
                ) {
                    let mut context = grant.context();
                    // The defending player comes from the attack, even if a
                    // replacement changed the actual recipient of its damage.
                    let attack = self
                        .state
                        .attackers
                        .iter()
                        .find(|attack| attack.card == dealer.card);
                    context.defender = Some(
                        self.defending_player_for_attack(attack.and_then(|attack| attack.defender)),
                    );
                    self.queue_combat_damage_recipient(
                        &source,
                        usize::from(grant.ability),
                        Some(Box::new(context)),
                        recipient,
                        receipt,
                    );
                }
            }
        }
    }

    pub(super) fn attached_combat_damage_recipient_triggers(&mut self, events: &[DamageEvent]) {
        if !events.iter().any(|event| event.combat && event.amount > 0) {
            return;
        }
        let observes = |ability: &crate::cards::TriggeredAbility| {
            !ability.condition.is_granted()
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::AttachedDealtCombatDamageToPlayerOrBattle
                        | TriggerCondition::AttachedDealtCombatDamageToCreature
                )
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
                let Some(recipient) = self.damage_recipient(event.target, 1 | BATTLE_KIND) else {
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
                    let creatures = ability.condition.event()
                        == TriggerCondition::AttachedDealtCombatDamageToCreature;
                    for (&recipient, &amount) in &hits {
                        let matches = match recipient {
                            DamageRecipient::Player(_) => !creatures,
                            DamageRecipient::Permanent(object) => {
                                let mask = if creatures { 1 } else { BATTLE_KIND };
                                self.current_kinds(object.card) & mask != 0
                            }
                        };
                        if !matches {
                            continue;
                        }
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
                self.damage_recipient(event.target, BATTLE_KIND)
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
                    let player_hit = matches!(recipient, DamageRecipient::Player(_));
                    let qualifies = match condition {
                        TriggerCondition::ControlledCreatureCombatDamageOpponentCohort => {
                            recipient == DamageRecipient::Player(source.controller.other())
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
                    let packet = self.state.pending_trigger_mut();
                    packet.refer_objects(contributors);
                    let battle = match recipient {
                        DamageRecipient::Player(player) => {
                            packet.event_player = Some(player);
                            packet.damage_event = Some(DamageTriggerView {
                                dealer,
                                player,
                                amount,
                                combat: true,
                            });
                            None
                        }
                        DamageRecipient::Permanent(battle) => Some(battle),
                    };
                    packet
                        .event_object
                        .as_mut()
                        .or_rollback("event object")
                        .facts = EventObjectFacts::CombatDamageCohort { battle, amount };
                }
            }
        }
    }

    fn queue_combat_damage_recipient(
        &mut self,
        source: &ObjectView,
        index: usize,
        grant: Option<Box<AttachmentTriggerView>>,
        recipient: DamageRecipient,
        receipt: CreatureCombatEventView,
    ) {
        if !self.queue_trigger_from(source, index, grant) {
            return;
        }
        let trigger = self
            .state
            .pending_triggers
            .last_mut()
            .or_rollback("pending trigger");
        trigger.creature_combat_event = Some(Box::new(receipt));
        match recipient {
            DamageRecipient::Player(player) => {
                trigger.event_player = Some(player);
                trigger.damage_event = Some(DamageTriggerView {
                    dealer: Some(receipt.dealer),
                    player,
                    amount: receipt.amount,
                    combat: true,
                });
            }
            DamageRecipient::Permanent(object) => {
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
            row.view.spell_controllers |= view.spell_controllers;
            row.view.giant_controllers |= view.giant_controllers;
            row.view.wizard_controllers |= view.wizard_controllers;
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
            // One occurrence per source per simultaneous batch, regardless of
            // how many players or permanents actually received combat damage.
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::SourceDealtCombatDamage
                    && !ability.condition.is_granted()
                    && events.iter().any(|event| {
                        event.combat
                            && event.amount > 0
                            && event.source.reference == source.reference
                    })
                {
                    self.queue_trigger(&source, index);
                }
            }
            let Some(recipient) = source.attached_to else {
                continue;
            };
            if !self.on_battlefield(recipient.card)
                || self.object_ref(recipient.card) != recipient
                || !self.is_creature(recipient.card)
            {
                continue;
            }
            let amount = events
                .iter()
                .filter(|event| {
                    event.amount > 0 && event.combat && event.source.reference == recipient
                })
                .map(|event| event.amount as u128)
                .try_fold(0u128, u128::checked_add)
                .capacity("equipped combat damage exhausted");
            if amount == 0 {
                continue;
            }
            for (index, ability) in source.trigger_templates() {
                let event = ability.condition.event();
                if event == TriggerCondition::SourceDealtCombatDamage
                    && ability.condition.is_granted()
                    && let Some((wearer, grants)) = self.attachment_trigger_source(&source, index)
                {
                    for grant in grants {
                        self.queue_trigger_from(&wearer, index, Some(Box::new(grant)));
                    }
                } else if event == TriggerCondition::AttachedDealtCombatDamage
                    && self.queue_trigger(&source, index)
                {
                    let trigger = self.state.pending_trigger_mut();
                    trigger.refer_objects([recipient]);
                    if ability.program.iter().any(|instruction| {
                        matches!(
                            instruction,
                            Instruction::PutCountersScaled {
                                amount: AmountValue::CreatureCombatDamageAmount,
                                ..
                            }
                        )
                    }) {
                        trigger.creature_combat_event = Some(Box::new(CreatureCombatEventView {
                            dealer: recipient,
                            amount,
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
                        == TriggerCondition::SourceDealtCombatDamage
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
                static_origin: None,
                granted: true,
                origin: grant.origin,
            };
            self.queue_trigger_from(&source, usize::from(grant.ability), Some(Box::new(context)));
        }
    }

    fn state_condition_met(
        &self,
        id: CardId,
        condition: TriggerCondition,
        counter_masks: &std::cell::OnceCell<[u128; 2]>,
    ) -> bool {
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
            TriggerCondition::StateControllerLacksPermanentWithCounter(kind) => {
                let controller = self.state.objects[id as usize].controller;
                counter_masks.get_or_init(|| self.controlled_permanent_counter_masks())
                    [controller.index()]
                    & kind.history_bit()
                    == 0
            }
            _ => false,
        }
    }

    fn controlled_permanent_counter_masks(&self) -> [u128; 2] {
        let mut masks = [0; 2];
        for (id, permanent) in self.state.objects.iter().enumerate() {
            if permanent.zone != Zone::Battlefield {
                continue;
            }
            let amounts = self.counter_amounts(id as CardId);
            let mask = &mut masks[permanent.controller.index()];
            *mask |= amounts.named_mask();
            for kind in [
                CounterKind::PlusOne,
                CounterKind::MinusOne,
                CounterKind::Stun,
                CounterKind::Loyalty,
                CounterKind::Lore,
            ] {
                if amounts.get(kind) != 0 {
                    *mask |= kind.history_bit();
                }
            }
        }
        masks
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

    fn queue_granted_state_triggers(&mut self, counter_masks: &std::cell::OnceCell<[u128; 2]>) {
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
                    && self.state_condition_met(holder.card, condition, counter_masks)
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
        let counter_masks = std::cell::OnceCell::new();
        self.queue_granted_state_triggers(&counter_masks);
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
                            && self.state_condition_met(
                                id,
                                ability.condition.event(),
                                &counter_masks,
                            )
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
                    || !self.state_condition_met(
                        source.reference.card,
                        ability.condition.event(),
                        &counter_masks,
                    )
                {
                    continue;
                }
                let Some((definition, slot, cohort)) = source.trigger_template_identity(index)
                else {
                    continue;
                };
                let matches = |item: &SpellView| {
                    !item.is_copy
                        && item.source_ability_origin == origin
                        && item.acquired_link_cohort == cohort
                        && item.source.is_some_and(|identity| {
                            identity.object == source.reference && identity.card == source.card
                        })
                        && item.kind == (StackKind::TriggeredAbility { ability: slot })
                        && item.trigger_definition() == definition
                        && item
                            .attachment_trigger
                            .as_ref()
                            .is_none_or(|grant| !grant.granted)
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
                    trigger.condition.event(), TriggerCondition::StateCounterAtLeast { .. }
                        | TriggerCondition::StateControllerLacksLegendarySubtype(_)
                        | TriggerCondition::StateControllerLacksPermanentWithCounter(_)
                )))
    }
}
