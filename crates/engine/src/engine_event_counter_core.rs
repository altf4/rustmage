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
        use TriggerCondition::{ControlledInstantSorceryDealsDamage, ControlledSpellDealsDamage};
        if !self.state.damage_sources.iter().any(|&id| {
            self.has_trigger(id, |a| {
                matches!(
                    a.condition.event(),
                    ControlledSpellDealsDamage | ControlledInstantSorceryDealsDamage
                )
            })
        }) {
            return;
        }
        // Group the actual positive dealers once by controller and qualifying
        // spell type. A batch hitting several recipients contributes one row
        // per spell to each applicable list, including copies and delayed damage.
        let mut all = [Vec::new(), Vec::new()];
        let mut instant_sorcery = [Vec::new(), Vec::new()];
        for hit in events {
            if hit.amount <= 0 || !hit.source.facts.spell {
                continue;
            }
            let seat = hit.source.controller.index();
            all[seat].push(hit.source.reference);
            if hit.source.facts.instant_or_sorcery_spell() {
                instant_sorcery[seat].push(hit.source.reference);
            }
        }
        if all.iter().all(Vec::is_empty) {
            return;
        }
        for group in all.iter_mut().chain(&mut instant_sorcery) {
            linear::order(group, |dealer| linear::identity(Some(*dealer)));
            group.dedup();
        }
        for (observer, grant) in self.indexed_trigger_sources(&self.state.damage_sources) {
            for (index, ability) in observer.trigger_templates_from(grant.as_ref()) {
                let dealers = match ability.condition.event() {
                    ControlledSpellDealsDamage => &all,
                    ControlledInstantSorceryDealsDamage => &instant_sorcery,
                    _ => continue,
                };
                for &dealer in &dealers[observer.controller.index()] {
                    if self.queue_trigger_from(&observer, index, grant.map(Box::new)) {
                        self.state.pending_trigger_mut().refer_objects([dealer]);
                    }
                }
            }
        }
    }

    pub(super) fn controlled_spell_or_planeswalker_damage_triggers(
        &mut self,
        events: &[DamageEvent],
    ) {
        if self.state.damage_sources.is_empty() {
            return;
        }
        // A prevention effect or a delayed trigger can deal damage using
        // a spell that resolved earlier (CR 615.5, 603.7d). Use the actual
        // damage dealer, even when a different spell is resolving.
        let mut hits = std::collections::BTreeMap::new();
        for event in events.iter().filter(|event| {
            event.amount > 0 && event.source.facts.instant_sorcery_spell_or_planeswalker()
        }) {
            let Some(recipient) = self.damage_recipient(event.target, BATTLE_KIND) else {
                continue;
            };
            let controller = event.source.controller;
            if recipient == DamageRecipient::Player(controller) {
                continue;
            }
            let (amount, _) = hits
                .entry((controller, event.source.reference, recipient))
                .or_insert((0u128, event));
            *amount = amount
                .checked_add(event.amount as u128)
                .capacity("damage amount exhausted");
        }
        if hits.is_empty() {
            return;
        }
        for (observer, grant) in self.indexed_trigger_sources(&self.state.damage_sources) {
            for (index, ability) in observer.trigger_templates_from(grant.as_ref()) {
                let (opponents_only, color) = match ability.condition.event() {
                    TriggerCondition::ControlledInstantSorceryDamagesOpponentOrBattle => {
                        (false, None)
                    }
                    TriggerCondition::ControlledInstantSorceryDamagesOpponent => (true, None),
                    TriggerCondition::ControlledColorSpellOrPlaneswalkerDamagesOpponent(color) => {
                        (true, Some(color))
                    }
                    _ => continue,
                };
                for (&(controller, dealer, recipient), &(amount, event)) in &hits {
                    let matches_dealer = match color {
                        Some(color) => event.source.facts.has_color(color),
                        None => !event.combat && event.source.facts.instant_or_sorcery_spell(),
                    };
                    if observer.controller != controller
                        || !matches_dealer
                        || opponents_only && matches!(recipient, DamageRecipient::Permanent(_))
                        || !self.queue_trigger_from(&observer, index, grant.map(Box::new))
                    {
                        continue;
                    }
                    let reference = self
                        .state
                        .resolving
                        .as_ref()
                        .map(|resolution| &resolution.item)
                        .filter(|item| {
                            item.kind == StackKind::Spell
                                && item.source.is_some_and(|source| source.object == dealer)
                        })
                        .map_or(DamageSourceRef::Object(dealer), |item| {
                            DamageSourceRef::StackObject {
                                stack_object: item.id,
                            }
                        });
                    let packet = self.state.pending_trigger_mut();
                    packet.refer_sources([reference]);
                    match recipient {
                        DamageRecipient::Player(player) => {
                            packet.event_player = Some(player);
                            packet.damage_event = Some(DamageTriggerView {
                                dealer: Some(dealer),
                                player,
                                amount,
                                combat: event.combat,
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

    pub(super) fn damage_dealt_this_turn(&self, source: ObjectRef) -> u128 {
        let player_damage =
            [Player::P0, Player::P1].map(|player| self.damage_to_player_this_turn(source, player));
        let permanent_damage = self
            .state
            .permanent_damage_history
            .iter()
            .flat_map(|rows| rows.iter())
            .filter(|row| row.view.source == source)
            .map(|row| row.view.amount);
        player_damage
            .into_iter()
            .chain(permanent_damage)
            .try_fold(0u128, u128::checked_add)
            .capacity("damage dealt this turn amount exhausted")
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
            TriggerCondition::SourceCombatDamagePlayerOrBattle => Some((true, BATTLE_KIND)),
            TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker => {
                Some((true, PLANESWALKER_KIND))
            }
            TriggerCondition::SourceDealtCombatDamageToCreature => Some((false, 1)),
            _ => None,
        };
        let attackers = std::cell::OnceCell::new();
        let mut grants = std::collections::BTreeMap::<_, Vec<_>>::new();
        for grant in self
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
        {
            grants.entry(grant.recipient).or_default().push(grant);
        }
        let mut hits = std::collections::BTreeMap::<_, u128>::new();
        for event in events.iter().filter(|event| qualifies(event)) {
            let dealer = event.source.reference;
            if !self.on_battlefield(dealer.card)
                || self.object_ref(dealer.card) != dealer
                || !(self.has_trigger(dealer.card, |ability| {
                    !ability.condition.is_granted() && observed_kinds(ability.condition).is_some()
                }) || grants.contains_key(&dealer))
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
            for grant in grants
                .get(&dealer)
                .into_iter()
                .flatten()
                .copied()
                .filter(|grant| {
                    accepts(grant.granting_card.triggers()[usize::from(grant.ability)].condition)
                })
            {
                if source.grant_available(
                    grant.grantor,
                    grant.granting_card,
                    grant.ability,
                    Some(grant.timestamp),
                ) {
                    let context = self.combat_damage_grant(grant, &attackers);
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
        const PLAYERS: usize = 0;
        const PLAYERS_AND_BATTLES: usize = 1;
        const CREATURES: usize = 2;
        let bucket = |ability: &crate::cards::TriggeredAbility| {
            if ability.condition.is_granted() {
                return None;
            }
            match ability.condition.event() {
                TriggerCondition::AttachedDealtCombatDamageToPlayer => Some(PLAYERS),
                TriggerCondition::AttachedDealtCombatDamageToPlayerOrBattle => {
                    Some(PLAYERS_AND_BATTLES)
                }
                TriggerCondition::AttachedDealtCombatDamageToCreature => Some(CREATURES),
                _ => None,
            }
        };
        let mut bearers = linear::IdSet::default();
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
                    && self.has_trigger(id, |ability| bucket(ability).is_some()))
                .then(|| {
                    bearers.insert(linear::identity(Some(bearer)));
                    (id, bearer)
                })
            })
            .collect();
        if observers.is_empty() {
            return;
        }

        let mut hits: Vec<_> = events
            .iter()
            .filter(|event| {
                event.combat
                    && event.amount > 0
                    && event.source.facts.battlefield
                    && event.source.facts.is_creature()
            })
            .filter_map(|event| {
                let dealer = linear::identity(Some(event.source.reference));
                if !bearers.contains(dealer) {
                    return None;
                }
                let recipient = match event.target {
                    Target::Player(player) => DamageRecipient::Player(player),
                    Target::Card(id) if self.on_battlefield(id) => {
                        DamageRecipient::Permanent(self.object_ref(id))
                    }
                    _ => return None,
                };
                Some((dealer, recipient, event.amount as u128))
            })
            .collect();
        // Match the previous recipient order within each observer's triggers.
        linear::order(&mut hits, |&(_, recipient, _)| match recipient {
            DamageRecipient::Player(player) => player.index() as u128,
            DamageRecipient::Permanent(object) => 2 + linear::identity(Some(object)),
        });
        linear::order(&mut hits, |&(dealer, _, _)| dealer);
        type DamageBuckets = [Vec<(DamageRecipient, u128)>; 3];
        let mut by_bearer = linear::IdMap::<DamageBuckets>::default();
        let mut permanent_kinds = linear::IdMap::<Option<u16>>::default();
        for group in hits.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)) {
            let (dealer, recipient, _) = group[0];
            let amount = group.iter().fold(0u128, |total, &(_, _, amount)| {
                total
                    .checked_add(amount)
                    .capacity("equipped combat damage exhausted")
            });
            let rows = by_bearer.entry(dealer);
            match recipient {
                DamageRecipient::Player(_) => {
                    rows[PLAYERS].push((recipient, amount));
                    rows[PLAYERS_AND_BATTLES].push((recipient, amount));
                }
                DamageRecipient::Permanent(object) => {
                    let kinds = *permanent_kinds
                        .entry(linear::identity(Some(object)))
                        .get_or_insert_with(|| self.current_kinds(object.card));
                    if kinds & 1 != 0 {
                        rows[CREATURES].push((recipient, amount));
                    }
                    if kinds & BATTLE_KIND != 0 {
                        rows[PLAYERS_AND_BATTLES].push((recipient, amount));
                    }
                }
            }
        }

        for (id, dealer) in observers {
            let Some(rows) = by_bearer.get(linear::identity(Some(dealer))) else {
                continue;
            };
            if rows.iter().all(Vec::is_empty) {
                continue;
            }
            let source = self.object_view(id);
            for (index, ability) in source.trigger_templates() {
                if let Some(group) = bucket(ability) {
                    for &(recipient, amount) in &rows[group] {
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
                let TriggerCondition::ControlledCombatDamageCohort(subtype) =
                    ability.condition.event()
                else {
                    continue;
                };
                let mut cohorts = std::collections::BTreeMap::<_, (u128, Vec<_>)>::new();
                for &(recipient, event) in &hits {
                    if event.source.controller == source.controller
                        && event.source.facts.has_subtype(subtype)
                    {
                        let (amount, contributors) = cohorts.entry(recipient).or_default();
                        *amount = amount
                            .checked_add(event.amount as u128)
                            .capacity("combat damage amount exhausted");
                        contributors.push(event.source.reference);
                    }
                }
                for (recipient, (amount, contributors)) in cohorts {
                    if !self.queue_trigger(&source, index) {
                        continue;
                    }
                    let packet = self.state.pending_trigger_mut();
                    packet.refer_objects(contributors);
                    let battle = match recipient {
                        DamageRecipient::Player(player) => {
                            packet.event_player = Some(player);
                            packet.damage_event = Some(DamageTriggerView {
                                dealer: None,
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
        // One occurrence per dealer across all recipients of this damage step.
        // Each printed or granted ability still generates an independent trigger.
        let observes = |condition| {
            matches!(
                condition,
                TriggerCondition::SourceDealtCombatDamage
                    | TriggerCondition::AttachedDealtDamage
                    | TriggerCondition::AttachedDealtCombatDamage
            )
        };
        let ids: Vec<_> = self
            .state
            .damage_sources
            .iter()
            .copied()
            .filter(|&id| self.has_trigger(id, |ability| observes(ability.condition.event())))
            .collect();
        let granted = self.temporary_damage_trigger_sources(observes);
        if ids.is_empty() && granted.is_empty() {
            return;
        }
        #[derive(Default)]
        struct DamageTotals {
            all: u128,
            combat: u128,
        }
        let mut totals = linear::IdMap::<DamageTotals>::default();
        for event in legality_work::rows(events)
            .iter()
            .filter(|event| event.amount > 0)
        {
            let hit = totals.entry(linear::identity(Some(event.source.reference)));
            let amount = event.amount as u128;
            hit.all = hit.all.checked_add(amount).capacity("damage exhausted");
            if event.combat {
                hit.combat = hit
                    .combat
                    .checked_add(amount)
                    .capacity("combat damage exhausted");
            }
        }
        if totals.values().is_empty() {
            return;
        }
        let sources = self
            .indexed_trigger_sources(&ids)
            .into_iter()
            .map(|(source, grant)| (source, grant, None))
            .chain(
                granted
                    .into_iter()
                    .map(|(source, grant, slot)| (source, Some(grant), Some(slot))),
            );
        for (source, grant, slot) in sources {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if slot.is_some_and(|exact| exact != index) {
                    continue;
                }
                let dealer = match ability.condition.event() {
                    TriggerCondition::SourceDealtCombatDamage => source.reference,
                    TriggerCondition::AttachedDealtDamage
                    | TriggerCondition::AttachedDealtCombatDamage => {
                        let Some(bearer) = source.attached_to else {
                            continue;
                        };
                        if !self.on_battlefield(bearer.card)
                            || self.object_ref(bearer.card) != bearer
                            || !self.is_creature(bearer.card)
                        {
                            continue;
                        }
                        bearer
                    }
                    _ => continue,
                };
                let Some(hit) = totals.get(linear::identity(Some(dealer))) else {
                    continue;
                };
                if ability.condition.event() == TriggerCondition::AttachedDealtDamage {
                    if self.queue_trigger_from(&source, index, grant.map(Box::new)) {
                        let controller = self.state.objects[dealer.card as usize].controller;
                        self.state
                            .pending_trigger_mut()
                            .set_event_object(EventObjectView {
                                object: dealer,
                                facts: EventObjectFacts::DamageDealtWithController {
                                    amount: hit.all,
                                    controller,
                                },
                                semantic_objects: None,
                                conniver_creature: None,
                                subtype_lki: None,
                            });
                    }
                } else if hit.combat > 0
                    && self.queue_trigger_from(&source, index, grant.map(Box::new))
                {
                    let trigger = self.state.pending_trigger_mut();
                    trigger.refer_objects([dealer]);
                    trigger.creature_combat_event = Some(Box::new(CreatureCombatEventView {
                        dealer,
                        amount: hit.combat,
                    }));
                }
            }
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
