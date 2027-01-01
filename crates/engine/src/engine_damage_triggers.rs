//! Damage observers and frozen amounts; no source graph is cloned.
use super::{event_counter_core::DamageRecipient, *};
use crate::cards::PLANESWALKER_KIND;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct SourceDamageHits {
    total: u128,
    creatures: BTreeSet<ObjectRef>,
    combat_damage_to_blocker: bool,
    planeswalkers: BTreeMap<ObjectRef, u128>,
}

fn creature_damage_condition(condition: TriggerCondition) -> bool {
    matches!(
        condition,
        TriggerCondition::SourceDealtDamageToCreature { .. }
            | TriggerCondition::SourceDealtDamageToOneOrMoreCreatures
            | TriggerCondition::SourceDealtCombatDamageToOneOrMoreBlockers
    )
}

#[derive(Default)]
struct SourceDamageGrants {
    total: bool,
    creatures: bool,
    planeswalkers: bool,
    slots: Vec<(usize, AttachmentTriggerView)>,
}

impl SourceDamageGrants {
    /// Index each granted slot once per dealer, even for many simultaneous hits.
    fn index(game: &Game) -> linear::IdMap<Self> {
        let observes = |condition: TriggerCondition| {
            condition.minimum_dealt_damage().is_some()
                || creature_damage_condition(condition)
                || condition == TriggerCondition::SourceDealtDamageToPlaneswalker
        };
        let mut granted = linear::IdMap::<Self>::default();
        let mut register = |grant: AttachmentTriggerView, slot: usize| {
            let condition = grant.granting_card.triggers()[slot].condition.event();
            let row = granted.entry(linear::identity(Some(grant.recipient)));
            row.total |= condition.minimum_dealt_damage().is_some();
            row.creatures |= creature_damage_condition(condition);
            row.planeswalkers |= condition == TriggerCondition::SourceDealtDamageToPlaneswalker;
            row.slots.push((slot, grant));
        };
        for (_, grant, slot) in game.temporary_damage_trigger_sources(observes) {
            register(grant, slot);
        }
        let providers: Vec<_> = game
            .state
            .damage_sources
            .iter()
            .copied()
            .filter(|&id| {
                game.state.objects[id as usize]
                    .card
                    .triggers()
                    .iter()
                    .any(|ability| {
                        ability.condition.is_granted() && observes(ability.condition.event())
                    })
            })
            .collect();
        for (_, grant) in game.indexed_trigger_sources(&providers) {
            if let Some(grant) = grant
                && let Some(origin) = grant.static_origin
                && observes(
                    grant.granting_card.triggers()[usize::from(origin.ability)]
                        .condition
                        .event(),
                )
            {
                register(grant, usize::from(origin.ability));
            }
        }
        granted
    }
}

#[derive(Default)]
struct ReceivedDamage {
    total: u128,
    combat: u128,
}

impl ReceivedDamage {
    fn to_self(&self, condition: TriggerCondition) -> Option<u128> {
        match condition {
            TriggerCondition::SelfDamaged => Some(self.total),
            TriggerCondition::SelfCombatDamaged => (self.combat > 0).then_some(self.combat),
            TriggerCondition::SelfDamagedAtLeast(minimum) => {
                (self.total >= u128::from(minimum)).then_some(self.total)
            }
            _ => None,
        }
    }
}

#[derive(Default)]
struct ControlledCreatureDamageHit {
    combat_amount: u128,
    deathtouch: Option<(DamageSource, u128, bool)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl characteristic_query::CharacteristicQuery<'_> {
    /// A damage source needs its exact characteristics, without the trigger
    /// multiplicities, public grants and other unrelated data of an object view.
    pub(super) fn damage_source(&self, object: CardId) -> DamageSource {
        let mut facts = self.world().damage_facts_in(object, Some(self));
        facts.toxic = self.toxic_value(object);
        DamageSource {
            exile_damaged_if_dies_this_turn: false,
            exile_damaged_creatures_only: false,
            facts,
            object,
            reference: self.object_ref(object),
            controller: facts.controller,
            keywords: self.keywords(object),
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn add_noncombat_color_totals(totals: &mut [u128; 5], colors: u8, amount: u128) {
    for color in crate::cards::ChoiceColor::ALL {
        if colors & (1 << color.index()) != 0 {
            let total = &mut totals[color.index()];
            *total = total
                .checked_add(amount)
                .capacity("noncombat damage history exhausted");
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn draw_many(&mut self, player: Player, amount: u128) {
        self.draw_many_interruptible(player, amount);
    }

    pub(super) fn object_modified_with<'a>(
        source: ObjectRef,
        has_counters: bool,
        mut attachments: impl Iterator<Item = (CardId, &'a Object)>,
        qualifies: impl Fn(CardId, &Object) -> bool,
    ) -> bool {
        has_counters
            || attachments.any(|(id, attachment)| {
                attachment.zone == Zone::Battlefield
                    && attachment.attached_to == Some(source)
                    && qualifies(id, attachment)
            })
    }

    pub(super) fn damage_facts(&self, id: CardId) -> DamageFacts {
        self.damage_facts_in(id, None)
    }

    /// A simultaneous damage batch reuses one board query. A speculative
    /// activation or cast still needs no layer query for a noncreature.
    fn damage_facts_in(
        &self,
        id: CardId,
        query: Option<&characteristic_query::CharacteristicQuery<'_>>,
    ) -> DamageFacts {
        use ability_world::CharacteristicWorld;
        let object = &self.state.objects[id as usize];
        let creature = object.zone == Zone::Battlefield && self.is_creature(id);
        let (base, stats) = if creature {
            query.map_or_else(|| self.layered_stats(id), |query| query.layered_stats(id))
        } else {
            (Stats::default(), Stats::default())
        };
        let reference = self.object_ref(id);
        let (enchanted_or_equipped, modifying_attachment) = if object.zone != Zone::Battlefield
            || self.state.attachment_sources.is_empty()
        {
            (false, false)
        } else if let Some(providers) = query.and_then(CharacteristicWorld::contributor_providers) {
            self.attachment_status_from(reference, providers.attachments_for(reference))
        } else {
            self.attachment_status(reference)
        };
        let counter = self.counter_amounts(id).has_any();
        let source_mana_value = self.source_mana_value(id);
        DamageFacts {
            odd_mana_value: ManaValueParity::Odd.matches(source_mana_value),
            source_mana_value,
            name: self.object_name(id),
            token: object.is_token(),
            controller: object.controller,
            kinds: self.current_kinds(id),
            colors: CharacteristicWorld::colors(self, id),
            power: stats.power,
            power_above_base: creature && stats.power > base.power,
            legendary_creature: creature && CharacteristicWorld::legendary(self, id),
            snow: CharacteristicWorld::snow(self, id),
            granted_subtypes: query
                .map_or_else(|| self.granted_subtypes(id), |query| query.subtypes(id)),
            card: if object.zone == Zone::Stack {
                self.effective_spell_card(id)
            } else {
                object.card
            },
            battlefield: object.zone == Zone::Battlefield,
            spell: object.zone == Zone::Stack,
            counter,
            plus_one: object.counters.plus_one > 0,
            modified: creature && (counter || modifying_attachment),
            enchanted_or_equipped,
            attacking: query.map_or_else(|| self.attacking(id), |query| query.attacking(id)),
            toxic: 0,
        }
    }

    /// Only committed positive damage reaches this point. Use the event's
    /// source facts so leaving play or changing control cannot move the credit.
    pub(super) fn record_noncombat_damage_dealt(&mut self, event: &DamageEvent) {
        if event.combat || event.source.facts.colors() == 0 {
            return;
        }
        let amount = u128::try_from(event.amount).capacity("positive damage");
        let totals = &mut self.state.players[event.source.controller.index()]
            .noncombat_damage_dealt_by_color_this_turn;
        add_noncombat_color_totals(totals, event.source.facts.colors(), amount);
    }

    fn damage_qualified(
        &self,
        source: &ObjectView,
        dealer: DamageSource,
        subject: DamageSubject,
        player: Player,
    ) -> bool {
        match subject {
            DamageSubject::CreatureToController => {
                dealer.facts.is_creature() && player == source.controller
            }
            DamageSubject::AnySources | DamageSubject::AnyNoncombatSources => true,
            DamageSubject::ControlledNoncombatSources => dealer.controller == source.controller,
            DamageSubject::ControlledSubtypes(subtypes) => {
                dealer.facts.battlefield
                    && dealer.controller == source.controller
                    && subtypes
                        .iter()
                        .any(|subtype| dealer.facts.has_subtype(subtype))
            }
            DamageSubject::ControlledFaceDownCreatures => {
                dealer.facts.battlefield
                    && dealer.controller == source.controller
                    && dealer.facts.is_creature()
                    && self.is_face_down(dealer.reference)
            }
            DamageSubject::ControlledLegendaryCreatures => {
                dealer.controller == source.controller && dealer.facts.legendary_creature
            }
            DamageSubject::Source => dealer.reference == source.reference,
            DamageSubject::SourceOrControlledInstantSorcerySpell => {
                dealer.reference == source.reference
                    || (dealer.controller == source.controller
                        && dealer.facts.spell
                        && dealer.facts.kinds & (4 | 8) != 0)
            }
            DamageSubject::SourceWithTurnDamageToPlayerAtLeast(minimum) => {
                dealer.reference == source.reference
                    && self.damage_to_player_this_turn(source.reference, player) >= minimum
            }
            DamageSubject::SourceOrEquippedCreature => {
                dealer.reference == source.reference
                    || source.attached_to == Some(dealer.reference) && dealer.facts.is_creature()
            }
            DamageSubject::SourceOrControlledEnchantedCreature => {
                dealer.reference == source.reference
                    || dealer.controller == source.controller
                        && dealer.facts.battlefield
                        && dealer.facts.is_creature()
                        && self.object_ref(dealer.object) == dealer.reference
                        && self.is_enchanted(dealer.object)
            }
            DamageSubject::Attached => {
                source.attached_to == Some(dealer.reference)
                    && self.on_battlefield(dealer.object)
                    && self.object_ref(dealer.object) == dealer.reference
            }
            DamageSubject::Creatures {
                filter,
                qualification,
            } => {
                let facts = dealer.facts;
                facts.battlefield
                    && facts.is_creature()
                    && filter
                        .relation
                        .matches(source.controller, dealer.controller)
                    && (!filter.other || dealer.reference != source.reference)
                    && filter
                        .subtype
                        .is_none_or(|subtype| facts.has_subtype(subtype))
                    && dealer.keywords.contains(filter.keyword)
                    && (!filter.attacking || facts.attacking)
                    && filter
                        .tokens
                        .is_none_or(|tokens| facts.is_token() == tokens)
                    && facts.kinds & filter.required_kinds == filter.required_kinds
                    && match qualification {
                        DamageQualification::Any => true,
                        DamageQualification::EnteredBattlefieldThisTurn => {
                            self.entered_this_turn(dealer.reference)
                        }
                        DamageQualification::PowerAboveBase => facts.power_above_base,
                        DamageQualification::Counter => facts.counter,
                        DamageQualification::PlusOne => facts.plus_one,
                        DamageQualification::Modified => facts.modified,
                        DamageQualification::Toxic => facts.toxic != 0,
                        DamageQualification::WithoutSubtype(subtype) => !facts.has_subtype(subtype),
                        DamageQualification::AllKinds(kinds) => facts.kinds & kinds == kinds,
                    }
            }
        }
    }

    /// CR 120.4b: capture actual damage after prevention and before its results.
    pub(super) fn source_damage_triggers(&mut self, events: &[DamageEvent]) {
        let granted = SourceDamageGrants::index(self);
        if self.state.damage_sources.is_empty() && granted.values().is_empty() {
            return;
        }
        let mut hits = BTreeMap::<ObjectRef, SourceDamageHits>::new();
        let blockers = std::cell::OnceCell::new();
        for event in events {
            let reference = event.source.reference;
            if event.amount <= 0
                || !self.on_battlefield(reference.card)
                || self.object_ref(reference.card) != reference
            {
                continue;
            }
            let grants = granted.get(linear::identity(Some(reference)));
            let wants_total = grants.is_some_and(|row| row.total)
                || self.has_trigger(reference.card, |ability| {
                    ability.condition.minimum_dealt_damage().is_some()
                });
            let wants_creatures = grants.is_some_and(|row| row.creatures)
                || self.has_trigger(reference.card, |ability| {
                    creature_damage_condition(ability.condition.event())
                });
            let wants_planeswalkers = grants.is_some_and(|row| row.planeswalkers)
                || self.has_trigger(reference.card, |ability| {
                    ability.condition.event() == TriggerCondition::SourceDealtDamageToPlaneswalker
                });
            if !wants_total && !wants_creatures && !wants_planeswalkers {
                continue;
            }
            let hit = hits.entry(reference).or_default();
            if wants_total {
                hit.total = hit
                    .total
                    .checked_add(event.amount as u128)
                    .capacity("damage dealt amount exhausted");
            }
            if (wants_creatures || wants_planeswalkers)
                && let Target::Card(id) = event.target
                && self.on_battlefield(id)
            {
                let kinds = self.current_kinds(id);
                if wants_creatures && kinds & 1 != 0 {
                    hit.creatures.insert(self.object_ref(id));
                    if event.combat {
                        hit.combat_damage_to_blocker |= blockers
                            .get_or_init(|| linear::IdSet::cards(&self.state.blocking))
                            .contains(id);
                    }
                }
                if wants_planeswalkers && kinds & PLANESWALKER_KIND != 0 {
                    let amount = hit.planeswalkers.entry(self.object_ref(id)).or_default();
                    *amount = amount
                        .checked_add(event.amount as u128)
                        .capacity("damage dealt to planeswalker exhausted");
                }
            }
        }
        for (reference, hit) in hits {
            let source = self.object_view(reference.card);
            let templates = source
                .trigger_templates()
                .map(|(index, ability)| (index, ability, None))
                .chain(
                    granted
                        .get(linear::identity(Some(reference)))
                        .into_iter()
                        .flat_map(|row| &row.slots)
                        .map(|(index, grant)| {
                            (
                                *index,
                                &grant.granting_card.triggers()[*index],
                                Some(*grant),
                            )
                        }),
                );
            for (index, ability, grant) in templates {
                match ability.condition.event() {
                    TriggerCondition::SourceDealtDamageToCreature { any_subtype: types } => {
                        for &recipient in &hit.creatures {
                            if (types.is_empty()
                                || types.iter().any(|t| self.has_subtype(recipient.card, t)))
                                && self.queue_trigger_from(&source, index, grant.map(Box::new))
                            {
                                self.state.pending_trigger_mut().refer_objects([recipient]);
                            }
                        }
                    }
                    TriggerCondition::SourceDealtCombatDamageToOneOrMoreBlockers
                        if hit.combat_damage_to_blocker =>
                    {
                        self.queue_trigger_from(&source, index, grant.map(Box::new));
                    }
                    TriggerCondition::SourceDealtDamageToOneOrMoreCreatures
                        if !hit.creatures.is_empty()
                            && self.queue_trigger_from(&source, index, grant.map(Box::new)) =>
                    {
                        self.state
                            .pending_trigger_mut()
                            .refer_objects(hit.creatures.iter().copied());
                    }
                    TriggerCondition::SourceDealtDamageToPlaneswalker => {
                        for (&recipient, &amount) in &hit.planeswalkers {
                            if self.queue_trigger_from(&source, index, grant.map(Box::new)) {
                                self.capture_damage_received_trigger(
                                    ability.program,
                                    recipient,
                                    amount,
                                );
                            }
                        }
                    }
                    _ => {}
                }
                if ability
                    .condition
                    .minimum_dealt_damage()
                    .is_some_and(|minimum| hit.total >= minimum)
                    && self.queue_trigger_from(&source, index, grant.map(Box::new))
                {
                    self.state
                        .pending_trigger_mut()
                        .set_event_object(EventObjectView {
                            object: reference,
                            facts: EventObjectFacts::DamageDealt { amount: hit.total },
                            semantic_objects: None,
                            conniver_creature: None,
                            subtype_lki: None,
                        });
                }
            }
        }
    }

    /// Count only the actual damage this instant or sorcery dealt to its sole
    /// distinct creature target, after prevention and redirection.
    pub(super) fn controlled_spell_target_damage_triggers(&mut self, events: &[DamageEvent]) {
        if self.state.damage_sources.is_empty() {
            return;
        }
        let Some(resolution) = self.state.resolving.as_ref() else {
            return;
        };
        if !resolution.original_single_spell_card_target {
            return;
        }
        let spell = &resolution.item;
        let Some(target) = spell.targets.first().and_then(|bound| bound.object) else {
            return;
        };
        let source = spell
            .source
            .or_rollback("resolving instant or sorcery has a source");
        let amount = events
            .iter()
            .filter(|event| {
                event.amount > 0
                    && event.source.reference == source.object
                    && event.target == Target::Card(target.card)
            })
            .fold(0u128, |sum, event| {
                sum.checked_add(u128::try_from(event.amount).capacity("positive damage"))
                    .capacity("spell target damage amount exhausted")
            });
        if amount == 0
            || self.object_ref(target.card) != target
            || !self.on_battlefield(target.card)
            || !self.is_creature(target.card)
        {
            return;
        }
        let controller = spell.controller;
        let spell_id = spell.id;
        for (observer, grant) in self.indexed_trigger_sources(&self.state.damage_sources) {
            if observer.controller != controller {
                continue;
            }
            for (index, ability) in observer.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event()
                    == TriggerCondition::ControlledSpellDamagesSoleCreatureTarget
                    && self.queue_trigger_from(&observer, index, grant.map(Box::new))
                {
                    let packet = self.state.pending_trigger_mut();
                    packet.set_event_object(EventObjectView {
                        object: target,
                        facts: EventObjectFacts::DamageDealt { amount },
                        semantic_objects: None,
                        conniver_creature: None,
                        subtype_lki: None,
                    });
                    packet.refer_sources([DamageSourceRef::StackObject {
                        stack_object: spell_id,
                    }]);
                }
            }
        }
    }

    /// The hit is measured after prevention and before its results, including
    /// the counters placed by wither. Damage already marked never changes toughness.
    pub(super) fn creature_toughness_damage_triggers(&mut self, events: &[DamageEvent]) {
        let condition = TriggerCondition::ControlledNoncombatDamageMatchesCreatureToughness;
        if !self
            .state
            .damage_sources
            .iter()
            .any(|&id| self.has_trigger(id, |ability| ability.condition.event() == condition))
        {
            return;
        }
        let mut hits = std::collections::BTreeMap::new();
        for event in events {
            if event.combat || event.amount <= 0 {
                continue;
            }
            let Target::Card(id) = event.target else {
                continue;
            };
            if self.on_battlefield(id) && self.is_creature(id) {
                let amount = hits
                    .entry((self.object_ref(id), event.source))
                    .or_insert(0i128);
                *amount = amount
                    .checked_add(event.amount)
                    .capacity("damage-received amount exhausted");
            }
        }
        hits.retain(|(recipient, _), amount| self.stats(recipient.card).toughness == *amount);
        if hits.is_empty() {
            return;
        }
        for (observer, grant) in self.indexed_trigger_sources(&self.state.damage_sources) {
            for (index, ability) in observer.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() != condition {
                    continue;
                }
                for (&(recipient, dealer), &amount) in &hits {
                    if dealer.controller == observer.controller
                        && self.queue_trigger_from(&observer, index, grant.map(Box::new))
                    {
                        self.capture_damage_received_trigger(
                            ability.program,
                            recipient,
                            amount as u128,
                        );
                        self.state
                            .pending_trigger_mut()
                            .refer_objects([recipient, dealer.reference]);
                    }
                }
            }
        }
    }

    pub(super) fn live_combat_damage_dealer(&self, item: &SpellView) -> Option<CardId> {
        let dealer = item
            .creature_combat_event
            .as_ref()
            .map(|event| event.dealer)
            .or_else(|| {
                item.damage_event
                    .filter(|event| event.combat)
                    .and_then(|event| event.dealer)
            })?;
        (self.on_battlefield(dealer.card) && self.object_ref(dealer.card) == dealer)
            .then_some(dealer.card)
    }

    pub(super) fn player_damage_triggers(&mut self, events: &[DamageEvent]) {
        if self.state.damage_sources.is_empty() && self.state.temporary_abilities.is_none() {
            return;
        }
        // One dealer damaging one player simultaneously is one occurrence,
        // regardless of the number of assignment fragments in the event batch.
        let mut hits = BTreeMap::new();
        for event in events {
            if event.amount <= 0 {
                continue;
            }
            let Target::Player(player) = event.target else {
                continue;
            };
            let (_, amount) = hits
                .entry((event.source.reference, player, event.combat))
                .or_insert((event.source, 0u128));
            *amount = amount
                .checked_add(u128::try_from(event.amount).capacity("positive damage"))
                .capacity("damage amount exhausted");
        }
        if hits.is_empty() {
            return;
        }
        let indexed = self.indexed_trigger_sources(&self.state.damage_sources);
        let sources = indexed
            .into_iter()
            .map(|(source, grant)| (source, grant, None))
            .chain(
                self.controlled_player_damage_trigger_sources()
                    .into_iter()
                    .chain(self.temporary_damage_trigger_sources(|condition| {
                        matches!(condition, TriggerCondition::PlayerDamaged { .. })
                    }))
                    .map(|(source, grant, ability)| (source, Some(grant), Some(ability))),
            );
        for (source, grant, exact_ability) in sources {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if exact_ability.is_some_and(|exact| exact != index) {
                    continue;
                }
                let condition = ability.condition.event();
                if condition == TriggerCondition::CombatDamageToController {
                    let player = source.controller;
                    let amount = hits
                        .iter()
                        .filter_map(|(&(_, recipient, combat), &(_, amount))| {
                            (combat && recipient == player).then_some(amount)
                        })
                        .try_fold(0u128, u128::checked_add)
                        .capacity("damage amount exhausted");
                    if amount != 0 {
                        self.queue_damage_trigger(
                            &source,
                            index,
                            grant,
                            DamageTriggerView {
                                dealer: None,
                                player,
                                amount,
                                combat: true,
                            },
                            Some(self.state.active),
                            Vec::new(),
                        );
                    }
                    continue;
                }
                let (subject, combat_only, opponent_only, one_or_more, enchanted_player) =
                    match condition {
                        TriggerCondition::PlayerDamaged {
                            subject,
                            combat_only,
                            opponent_only,
                            one_or_more,
                        } => (subject, combat_only, opponent_only, one_or_more, None),
                        TriggerCondition::AttachedPlayerDamaged
                        | TriggerCondition::CreatureDealsCombatDamageToEnchantedPlayer => {
                            let Some(player) = source.attached_to_player else {
                                continue;
                            };
                            let individual = condition
                                == TriggerCondition::CreatureDealsCombatDamageToEnchantedPlayer;
                            (
                                DamageSubject::AnySources,
                                individual,
                                false,
                                !individual,
                                Some(player),
                            )
                        }
                        _ => continue,
                    };
                // A source or attachment observes only one incarnation. Seek
                // directly to its hits instead of rescanning the entire combat.
                use std::ops::Bound::{Included, Unbounded};
                let exact = match subject {
                    DamageSubject::Source
                    | DamageSubject::SourceWithTurnDamageToPlayerAtLeast(_) => {
                        Some(source.reference)
                    }
                    DamageSubject::Attached => {
                        let Some(bearer) = source.attached_to else {
                            continue;
                        };
                        Some(bearer)
                    }
                    _ => None,
                };
                let range = exact.map_or((Unbounded, Unbounded), |dealer| {
                    (
                        Included((dealer, Player::P0, false)),
                        Included((dealer, Player::P1, true)),
                    )
                });
                let mut aggregate = BTreeMap::new();
                let names_dealer = !matches!(
                    subject,
                    DamageSubject::AnySources | DamageSubject::AnyNoncombatSources
                );
                for (&(_, player, combat), &(dealer, amount)) in hits.range(range) {
                    if (matches!(
                        subject,
                        DamageSubject::AnyNoncombatSources
                            | DamageSubject::ControlledNoncombatSources
                    ) && combat)
                        || ((condition
                            == TriggerCondition::CreatureDealsCombatDamageToEnchantedPlayer
                            || (combat_only && subject == DamageSubject::Attached))
                            && !dealer.facts.is_creature())
                        || (combat_only && !combat)
                        || (opponent_only && source.controller == player)
                        || enchanted_player.is_some_and(|enchanted| enchanted != player)
                        || !self.damage_qualified(&source, dealer, subject, player)
                    {
                        continue;
                    }
                    if one_or_more {
                        let total = aggregate.entry(player).or_insert((0u128, true, Vec::new()));
                        total.0 = total
                            .0
                            .checked_add(amount)
                            .capacity("damage amount exhausted");
                        total.1 &= combat;
                        if names_dealer {
                            total.2.push(dealer.reference);
                        }
                    } else {
                        self.queue_damage_trigger(
                            &source,
                            index,
                            grant,
                            DamageTriggerView {
                                dealer: Some(dealer.reference),
                                player,
                                amount,
                                combat,
                            },
                            Some(dealer.controller),
                            if names_dealer {
                                vec![dealer.reference]
                            } else {
                                Vec::new()
                            },
                        );
                    }
                }
                for (player, (amount, combat, objects)) in aggregate {
                    self.queue_damage_trigger(
                        &source,
                        index,
                        grant,
                        DamageTriggerView {
                            dealer: None,
                            player,
                            amount,
                            combat,
                        },
                        None,
                        objects,
                    );
                }
            }
        }
    }

    pub(super) fn excess_damage_triggers(&mut self, recipients: &[ExcessDamageRecipient]) {
        if recipients.is_empty() {
            return;
        }
        // Classify after the damage results, before state-based actions. Grouped
        // triggers see a seat once; individual triggers retain the exact recipient.
        let mut damaged_creatures = 0u8;
        let mut permanents = Vec::new();
        for &hit in recipients {
            let id = hit.object.card;
            if !self.on_battlefield(id) || self.object_ref(id) != hit.object {
                continue;
            }
            let kinds = self.current_kinds(id);
            if kinds & (1 | 64) == 0 {
                continue;
            }
            let controller = self.state.objects[id as usize].controller;
            if hit.noncombat > 0 && kinds & 1 != 0 {
                damaged_creatures |= 1 << controller.index();
            }
            permanents.push((hit, controller));
        }
        if permanents.is_empty() {
            return;
        }
        for (source, grant) in self.indexed_trigger_sources(&self.state.damage_sources) {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                match ability.condition.event() {
                    TriggerCondition::ExcessNoncombatDamageToCreatures { relation } => {
                        if [Player::P0, Player::P1].into_iter().any(|seat| {
                            damaged_creatures & (1 << seat.index()) != 0
                                && relation.matches(source.controller, seat)
                        }) {
                            self.queue_trigger_from(&source, index, grant.map(Box::new));
                        }
                    }
                    TriggerCondition::ExcessDamageToCreatureOrPlaneswalker {
                        relation,
                        noncombat_only,
                        damage_history,
                    } => {
                        // A sweeper may damage many recipients simultaneously. Read
                        // the turn's history once for this observer and source filter.
                        let qualified = (!damage_history.is_empty()).then(|| {
                            self.state
                                .permanent_damage_history
                                .as_ref()
                                .into_iter()
                                .flat_map(|rows| rows.iter())
                                .filter(|row| {
                                    row.view.has_contributor(source.controller, damage_history)
                                })
                                .map(|row| row.view.recipient)
                                .collect::<std::collections::BTreeSet<_>>()
                        });
                        for &(hit, controller) in &permanents {
                            let amount = if noncombat_only {
                                hit.noncombat
                            } else {
                                hit.total
                            };
                            if amount == 0 || !relation.matches(source.controller, controller) {
                                continue;
                            }
                            if qualified
                                .as_ref()
                                .is_some_and(|objects| !objects.contains(&hit.object))
                            {
                                continue;
                            }
                            if self.queue_trigger_from(&source, index, grant.map(Box::new)) {
                                self.state.pending_trigger_mut().set_event_object(
                                    EventObjectView {
                                        object: hit.object,
                                        facts: EventObjectFacts::ExcessDamage { amount },
                                        semantic_objects: None,
                                        conniver_creature: None,
                                        subtype_lki: None,
                                    },
                                );
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Observe actual damage before loyalty loss or state-based departures.
    pub(super) fn controlled_creature_damage_to_player_or_planeswalker_triggers(
        &mut self,
        events: &[DamageEvent],
    ) {
        use TriggerCondition::{
            ControlledCreatureCombatDamagesPlaneswalker as CombatPlaneswalker,
            ControlledDeathtouchCreatureDamagesPlaneswalker as DeathtouchPlaneswalker,
            ControlledDeathtouchCreatureDamagesPlayerOrPlaneswalker as DeathtouchPlayerOrPlaneswalker,
        };
        if self.state.damage_sources.is_empty()
            || !events.iter().any(|event| {
                matches!(event.target, Target::Card(_) | Target::Player(_))
                    && (event.combat || event.source.keywords.contains(Keywords::DEATHTOUCH))
            })
            || !self.state.damage_sources.iter().any(|&id| {
                self.has_trigger(id, |ability| {
                    matches!(
                        ability.condition.event(),
                        CombatPlaneswalker
                            | DeathtouchPlaneswalker
                            | DeathtouchPlayerOrPlaneswalker
                    )
                })
            })
        {
            return;
        }
        // Several assignment fragments from the same creature to one recipient
        // are one hit. Keep combat and deathtouch qualifications independent.
        let mut hits = BTreeMap::<_, ControlledCreatureDamageHit>::new();
        for event in events {
            let dealer = event.source;
            let has_deathtouch = dealer.keywords.contains(Keywords::DEATHTOUCH);
            if !(event.combat || has_deathtouch)
                || event.amount <= 0
                || !dealer.facts.battlefield
                || !dealer.facts.is_creature()
            {
                continue;
            }
            let Some(recipient) = self.damage_recipient(event.target, PLANESWALKER_KIND) else {
                continue;
            };
            let hit = hits
                .entry((dealer.controller, dealer.reference, recipient))
                .or_default();
            if event.combat && matches!(recipient, DamageRecipient::Permanent(_)) {
                hit.combat_amount = hit
                    .combat_amount
                    .checked_add(event.amount as u128)
                    .capacity("creature combat damage to planeswalker exhausted");
            }
            if has_deathtouch {
                let (_, amount, combat) = hit.deathtouch.get_or_insert((dealer, 0, false));
                *amount = amount
                    .checked_add(event.amount as u128)
                    .capacity("deathtouch creature damage amount exhausted");
                *combat |= event.combat;
            }
        }
        if hits.is_empty() {
            return;
        }
        for (source, grant) in self.indexed_trigger_sources(&self.state.damage_sources) {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                let condition = ability.condition.event();
                if !matches!(
                    condition,
                    CombatPlaneswalker | DeathtouchPlaneswalker | DeathtouchPlayerOrPlaneswalker
                ) {
                    continue;
                }
                for (&(controller, dealer, recipient), hit) in &hits {
                    if controller != source.controller {
                        continue;
                    }
                    if condition == DeathtouchPlayerOrPlaneswalker {
                        if let Some((actor, amount, combat)) = hit.deathtouch
                            && self.queue_trigger_from(&source, index, grant.map(Box::new))
                        {
                            let packet = self.state.pending_trigger_mut();
                            Self::bind_damage_dealer(packet, actor, false);
                            match recipient {
                                DamageRecipient::Player(player) => {
                                    packet.event_player = Some(player);
                                    packet.damage_event = Some(DamageTriggerView {
                                        dealer: Some(dealer),
                                        player,
                                        amount,
                                        combat,
                                    });
                                }
                                DamageRecipient::Permanent(recipient) => {
                                    packet.damage_received =
                                        Some(Box::new(DamageReceivedView { recipient, amount }));
                                }
                            }
                        }
                    } else if let DamageRecipient::Permanent(recipient) = recipient {
                        let amount = if condition == CombatPlaneswalker {
                            hit.combat_amount
                        } else {
                            hit.deathtouch.map_or(0, |(_, amount, _)| amount)
                        };
                        if amount == 0
                            || !self.queue_trigger_from(&source, index, grant.map(Box::new))
                        {
                            continue;
                        }
                        self.capture_damage_received_trigger(ability.program, recipient, amount);
                        if condition == CombatPlaneswalker {
                            self.state.pending_trigger_mut().creature_combat_event =
                                Some(Box::new(CreatureCombatEventView { dealer, amount }));
                        }
                    }
                }
            }
        }
    }

    pub(super) fn creature_received_damage_triggers(&mut self, events: &[DamageEvent]) {
        let has_printed_observers = self.state.damage_sources.iter().any(|&id| {
            self.has_trigger(id, |ability| {
                matches!(
                    ability.condition.event(),
                    TriggerCondition::CreatureDamaged { .. }
                        | TriggerCondition::PermanentDamaged { .. }
                        | TriggerCondition::SelfDamaged
                        | TriggerCondition::SelfCombatDamaged
                        | TriggerCondition::SelfDamagedAtLeast(_)
                        | TriggerCondition::AttachedCreatureDamaged
                )
            })
        });
        let has_temporary_observers =
            self.state
                .temporary_abilities
                .as_ref()
                .is_some_and(|grants| {
                    grants.iter().any(|grant| {
                        matches!(
                            grant.granting_card.triggers()[usize::from(grant.ability)]
                                .condition
                                .event(),
                            TriggerCondition::SelfDamaged
                                | TriggerCondition::SelfCombatDamaged
                                | TriggerCondition::SelfDamagedAtLeast(_)
                        )
                    })
                });
        let has_turn_callbacks = self.state.combat_rules.as_ref().is_some_and(|rules| {
            rules.turn_callbacks.iter().any(|row| {
                row.event == crate::cards::TurnCallbackEvent::OpponentCreatureDealtDamage
            })
        });
        if !has_printed_observers && !has_temporary_observers && !has_turn_callbacks {
            return;
        }
        let mut hits = std::collections::BTreeMap::new();
        for event in events {
            let Target::Card(id) = event.target else {
                continue;
            };
            if event.amount <= 0 || !self.on_battlefield(id) {
                continue;
            }
            let hit = hits
                .entry(self.object_ref(id))
                .or_insert_with(ReceivedDamage::default);
            let amount = u128::try_from(event.amount).capacity("positive damage");
            hit.total = hit
                .total
                .checked_add(amount)
                .capacity("damage-received amount exhausted");
            if event.combat {
                // This subtotal cannot overflow before the checked total.
                hit.combat += amount;
            }
        }
        if hits.is_empty() {
            return;
        }
        if has_turn_callbacks {
            for &recipient in hits.keys() {
                if self.is_creature(recipient.card) {
                    self.damaged_creature_turn_callbacks(recipient);
                }
            }
        }
        let sources = self.indexed_trigger_sources(&self.state.damage_sources);
        for (source, grant) in sources {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                let condition = ability.condition.event();
                if !matches!(
                    condition,
                    TriggerCondition::CreatureDamaged { .. }
                        | TriggerCondition::PermanentDamaged { .. }
                        | TriggerCondition::SelfDamaged
                        | TriggerCondition::SelfCombatDamaged
                        | TriggerCondition::SelfDamagedAtLeast(_)
                        | TriggerCondition::AttachedCreatureDamaged
                ) {
                    continue;
                }
                if matches!(
                    condition,
                    TriggerCondition::SelfDamaged
                        | TriggerCondition::SelfCombatDamaged
                        | TriggerCondition::SelfDamagedAtLeast(_)
                ) {
                    let recipient = source.reference;
                    if let Some(amount) =
                        hits.get(&recipient).and_then(|hit| hit.to_self(condition))
                        && self.queue_trigger_from(&source, index, grant.map(Box::new))
                    {
                        self.capture_damage_received_trigger(ability.program, recipient, amount);
                    }
                    continue;
                }
                for (&recipient, hit) in &hits {
                    let amount = hit.total;
                    let controller = self.state.objects[recipient.card as usize].controller;
                    if !match condition {
                        TriggerCondition::AttachedCreatureDamaged => {
                            source.attached_to == Some(recipient)
                                && self.is_creature(recipient.card)
                                && self.attachment_recipient(source.id) == Some(recipient)
                        }
                        TriggerCondition::CreatureDamaged { relation } => {
                            self.is_creature(recipient.card)
                                && relation.matches(source.controller, controller)
                        }
                        TriggerCondition::PermanentDamaged { relation } => {
                            relation.matches(source.controller, controller)
                        }
                        _ => unreachable!("damage recipient condition"),
                    } {
                        continue;
                    }
                    if self.queue_trigger_from(&source, index, grant.map(Box::new)) {
                        self.capture_damage_received_trigger(ability.program, recipient, amount);
                    }
                }
            }
        }
        if has_temporary_observers {
            let grants = self
                .state
                .temporary_abilities
                .as_ref()
                .or_rollback("temporary abilities")
                .to_vec();
            for grant in grants {
                let ability = &grant.granting_card.triggers()[usize::from(grant.ability)];
                let Some(amount) = hits
                    .get(&grant.recipient)
                    .and_then(|hit| hit.to_self(ability.condition.event()))
                else {
                    continue;
                };
                if !(grant.permanent || grant.expires_turn == self.state.turn) {
                    continue;
                }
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
                if self.queue_trigger_from(
                    &source,
                    usize::from(grant.ability),
                    Some(Box::new(context)),
                ) {
                    self.capture_damage_received_trigger(ability.program, grant.recipient, amount);
                }
            }
        }
    }

    /// Freeze both controllers at the damage event, before any damage results.
    pub(super) fn opposing_damage_to_you_or_permanent_triggers(&mut self, events: &[DamageEvent]) {
        let condition = TriggerCondition::OpposingSourceDamagesYouOrControlledPermanent;
        let observers: Vec<_> = self
            .state
            .damage_sources
            .iter()
            .copied()
            .filter(|&id| self.has_trigger(id, |ability| ability.condition.event() == condition))
            .collect();
        if observers.is_empty() {
            return;
        }
        let mut rows = [Vec::new(), Vec::new()];
        for event in legality_work::rows(events)
            .iter()
            .filter(|event| event.amount > 0)
        {
            let recipient_controller = match event.target {
                Target::Player(player) => player,
                Target::Card(id) if self.can_receive_damage(id) => {
                    self.state.objects[id as usize].controller
                }
                _ => continue,
            };
            if recipient_controller == event.source.controller {
                continue;
            }
            rows[recipient_controller.index()].push(event);
        }
        // Keep the old (recipient, dealer) order without growing a comparison
        // tree. Collapse simultaneous hits once, before visiting observers.
        let hits = rows.map(|mut rows| {
            linear::order(&mut rows, |event| {
                linear::identity(Some(event.source.reference))
            });
            linear::order(&mut rows, |event| linear::target(event.target));
            let key = |event: &DamageEvent| (event.target, event.source.reference);
            rows.chunk_by(|left, right| key(left) == key(right))
                .map(|group| {
                    let (amount, combat) =
                        group.iter().fold((0u128, true), |(amount, combat), event| {
                            (
                                amount
                                    .checked_add(event.amount as u128)
                                    .capacity("opposing damage amount exhausted"),
                                combat && event.combat,
                            )
                        });
                    (group[0], amount, combat)
                })
                .collect::<Vec<_>>()
        });
        for (source, grant) in self.indexed_trigger_sources(&observers) {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() != condition {
                    continue;
                }
                // Eligibility and "that player" refer to the hit. Damage to
                // "that source's controller" looks up the same object later.
                let track_controller = ability.program.iter().any(|instruction| {
                    matches!(
                        instruction,
                        Instruction::DamagePlayers(PlayerSet::EventObjectController, _)
                    )
                });
                for &(event, amount, combat) in
                    legality_work::rows(&hits[source.controller.index()])
                {
                    let target = event.target;
                    let dealer = event.source;
                    if !self.queue_trigger_from(&source, index, grant.map(Box::new)) {
                        continue;
                    }
                    let recipient = match target {
                        Target::Card(id) => Some(self.object_ref(id)),
                        _ => None,
                    };
                    let packet = self.state.pending_trigger_mut();
                    Self::bind_damage_dealer(packet, dealer, track_controller);
                    if let Some(recipient) = recipient {
                        packet.damage_received =
                            Some(Box::new(DamageReceivedView { recipient, amount }));
                        packet.refer_objects([recipient]);
                    } else if let Target::Player(player) = target {
                        packet.damage_event = Some(DamageTriggerView {
                            dealer: Some(dealer.reference),
                            player,
                            amount,
                            combat,
                        });
                    }
                }
            }
        }
    }

    /// Observe hits after their results and before state-based actions.
    /// The event preserves the exact dealer even if it has already left.
    pub(super) fn per_source_damage_received_triggers(&mut self, events: &[DamageEvent]) {
        let observes = |condition: TriggerCondition| {
            matches!(
                condition.event(),
                TriggerCondition::SelfDamagedBySource
                    | TriggerCondition::SelfDamagedBySourceTrackController
            )
        };
        let has_printed_or_attached = self
            .state
            .damage_sources
            .iter()
            .any(|&id| self.has_trigger(id, |ability| observes(ability.condition)));
        let grants: Vec<_> = self
            .state
            .temporary_abilities
            .iter()
            .flat_map(|rows| rows.iter().copied())
            .filter(|grant| {
                (grant.permanent || grant.expires_turn == self.state.turn)
                    && observes(
                        grant.granting_card.triggers()[usize::from(grant.ability)].condition,
                    )
            })
            .collect();
        if !has_printed_or_attached && grants.is_empty() {
            return;
        }
        let mut hits =
            std::collections::BTreeMap::<ObjectRef, std::collections::BTreeMap<_, _>>::new();
        for event in events {
            let Target::Card(id) = event.target else {
                continue;
            };
            if event.amount <= 0 || !self.on_battlefield(id) {
                continue;
            }
            let (_, amount) = hits
                .entry(self.object_ref(id))
                .or_default()
                .entry(event.source.reference)
                .or_insert((event.source, 0u128));
            *amount = amount
                .checked_add(event.amount as u128)
                .capacity("per-source damage-received amount exhausted");
        }
        if has_printed_or_attached && !hits.is_empty() {
            for (recipient, grant) in self.indexed_trigger_sources(&self.state.damage_sources) {
                let Some(dealers) = hits.get(&recipient.reference) else {
                    continue;
                };
                for (index, ability) in recipient.trigger_templates_from(grant.as_ref()) {
                    if observes(ability.condition) {
                        for &(dealer, amount) in dealers.values() {
                            self.queue_per_source_damage_received(
                                &recipient, index, grant, dealer, amount,
                            );
                        }
                    }
                }
            }
        }
        for grant in grants {
            let Some(dealers) = hits.get(&grant.recipient) else {
                continue;
            };
            let recipient = self.object_view(grant.recipient.card);
            if recipient.grant_available(
                grant.grantor,
                grant.granting_card,
                grant.ability,
                Some(grant.timestamp),
            ) {
                for &(dealer, amount) in dealers.values() {
                    self.queue_per_source_damage_received(
                        &recipient,
                        usize::from(grant.ability),
                        Some(grant.context()),
                        dealer,
                        amount,
                    );
                }
            }
        }
    }

    fn queue_per_source_damage_received(
        &mut self,
        recipient: &ObjectView,
        index: usize,
        grant: Option<AttachmentTriggerView>,
        dealer: DamageSource,
        amount: u128,
    ) {
        if !self.queue_trigger_from(recipient, index, grant.map(Box::new)) {
            return;
        }
        let packet = self.state.pending_trigger_mut();
        let track_controller = packet.triggered_ability().condition.event()
            == TriggerCondition::SelfDamagedBySourceTrackController;
        Self::bind_damage_dealer(packet, dealer, track_controller);
        packet.damage_received = Some(Box::new(DamageReceivedView {
            recipient: recipient.reference,
            amount,
        }));
    }

    fn bind_damage_dealer(packet: &mut SpellView, dealer: DamageSource, track_controller: bool) {
        packet.event_player = Some(dealer.controller);
        packet.set_event_object(EventObjectView {
            object: dealer.reference,
            facts: if track_controller {
                EventObjectFacts::DamageActor(dealer)
            } else {
                EventObjectFacts::DamageActorAtEvent(dealer)
            },
            semantic_objects: None,
            conniver_creature: None,
            subtype_lki: None,
        });
    }

    fn capture_damage_received_trigger(
        &mut self,
        program: &[Instruction],
        recipient: ObjectRef,
        amount: u128,
    ) {
        if program.iter().any(|instruction| {
            instruction.uses_event_damage_actor()
                || matches!(
                    instruction,
                    Instruction::DamagePlayers(PlayerSet::EventObjectController, _)
                )
        }) {
            self.bind_trigger_damage_actor(recipient);
        } else if program.iter().any(|instruction| {
            matches!(
                instruction,
                Instruction::May {
                    player: PlayerSet::EventObjectController,
                    ..
                } | Instruction::ExileTopLibrary {
                    players: PlayerSet::EventObjectController,
                    ..
                }
            )
        }) {
            let controller = self.state.objects[recipient.card as usize].controller;
            self.state
                .pending_trigger_mut()
                .set_event_object(EventObjectView {
                    object: recipient,
                    facts: EventObjectFacts::Controller(controller),
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                });
        }
        self.state.pending_trigger_mut().damage_received =
            Some(Box::new(DamageReceivedView { recipient, amount }));
    }

    fn queue_damage_trigger(
        &mut self,
        source: &ObjectView,
        index: usize,
        grant: Option<AttachmentTriggerView>,
        event: DamageTriggerView,
        dealer_controller: Option<Player>,
        semantic_dealers: Vec<ObjectRef>,
    ) {
        if !self.queue_trigger_from(source, index, grant.map(Box::new)) {
            return;
        }
        let ability = self
            .state
            .pending_triggers
            .last()
            .or_rollback("pending trigger")
            .triggered_ability();
        let program = ability.program;
        let copy_dealer = program
            .iter()
            .any(|op| op.copies_subject(Subject::Entering));
        let recipe = event
            .dealer
            .filter(|dealer| {
                copy_dealer
                    && self.on_battlefield(dealer.card)
                    && self.object_ref(dealer.card) == *dealer
            })
            .map(|dealer| (dealer, self.copiable_recipe(dealer)));
        let packet = self.state.pending_trigger_mut();
        let retain_event_player = ability.condition.event()
            == TriggerCondition::CombatDamageToController
            || program.iter().any(|instruction| {
                matches!(
                    instruction,
                    Instruction::ExileLibraryTopFaceDownPlay {
                        beneficiary: PlayerSet::EventPlayer,
                        ..
                    }
                )
            });
        packet.damage_event = Some(event);
        let combat_dealer = event.combat
            && matches!(
                ability.condition.event(),
                TriggerCondition::PlayerDamaged {
                    subject: DamageSubject::Source | DamageSubject::Attached,
                    ..
                }
            );
        let cohort = event.combat && event.dealer.is_none() && !semantic_dealers.is_empty();
        if combat_dealer {
            packet.creature_combat_event = event.dealer.map(|dealer| {
                Box::new(CreatureCombatEventView {
                    dealer,
                    amount: event.amount,
                })
            });
        }
        packet.refer_objects(semantic_dealers);
        if cohort {
            packet
                .event_object
                .as_mut()
                .or_rollback("combat contributors")
                .facts = EventObjectFacts::CombatDamageCohort {
                battle: None,
                amount: event.amount,
            };
        }
        if let Some((dealer, recipe)) = recipe {
            packet.entering_object = Some(dealer);
            packet.set_event_object(EventObjectView {
                object: dealer,
                facts: EventObjectFacts::Copiable(recipe),
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            });
        }
        if let Some((dealer, controller)) = event.dealer.zip(dealer_controller)
            && program.iter().any(|instruction| {
                matches!(
                    instruction,
                    Instruction::MayPayLife {
                        payer: crate::cards::LifePayer::DamageDealer,
                        ..
                    } | Instruction::GrantExiled(crate::cards::ExileGrant {
                        recipient: crate::cards::ExileRecipient::Player(
                            PlayerSet::EventObjectController
                        ),
                        ..
                    }) | Instruction::ExileTopLibrary {
                        result: crate::cards::LibraryExile::Grant(crate::cards::ExileGrant {
                            recipient: crate::cards::ExileRecipient::Player(
                                PlayerSet::EventObjectController
                            ),
                            ..
                        }),
                        ..
                    }
                )
            })
        {
            packet.set_event_object(EventObjectView {
                object: dealer,
                facts: EventObjectFacts::Controller(controller),
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            });
        }
        if retain_event_player {
            packet.event_player = dealer_controller;
        } else if combat_dealer || cohort {
            packet.event_player = Some(event.player);
        }
    }
}
