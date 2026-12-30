//! Owned turn-duration delayed triggers with exact event subjects.
use super::*;
use crate::cards::TurnCallbackEvent;

#[cfg(feature = "test-support")]
thread_local! {
    static COMBAT_COHORT_DAMAGE_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_combat_cohort_damage_rows() -> usize {
        COMBAT_COHORT_DAMAGE_ROWS.replace(0)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TurnCallbackView {
    pub event: TurnCallbackEvent,
    pub once: bool,
    /// Snapshot the linked choices now, before future chapters or control changes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<crate::CardName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry: Option<TurnCallbackExpiry>,
    pub item: SpellView,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum TurnCallbackExpiry {
    /// The next actual turn of this packet's controller has not yet begun.
    EndOfNextTurn,
    /// Expire in this specific turn's cleanup.
    EndOfTurn(u32),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn is_player_or_planeswalker_damage(&self, event: &DamageEvent) -> bool {
        match event.target {
            Target::Player(_) => true,
            Target::Card(id) => self.on_battlefield(id) && self.current_kinds(id) & 64 != 0,
            _ => false,
        }
    }
    pub(super) fn creature_death_turn_callbacks(&mut self, events: &[ZoneChange]) {
        if !self.state.combat_rules.as_ref().is_some_and(|rules| {
            rules.turn_callbacks.iter().any(|row| {
                matches!(
                    row.event,
                    TurnCallbackEvent::AnyCreatureDeath
                        | TurnCallbackEvent::ControlledCreatureDeath
                        | TurnCallbackEvent::ControlledNontokenCreatureDeath
                )
            })
        }) {
            return;
        }
        for event in events {
            if event.is_creature_death() && !event.death_triggers_suppressed() {
                self.queue_matching_turn_callbacks(None, None, |row| {
                    let controlled = row.item.controller == event.before.controller;
                    match row.event {
                        TurnCallbackEvent::AnyCreatureDeath => true,
                        TurnCallbackEvent::ControlledCreatureDeath => controlled,
                        TurnCallbackEvent::ControlledNontokenCreatureDeath => {
                            controlled && !event.before.is_token()
                        }
                        _ => false,
                    }
                });
            }
        }
    }

    pub(super) fn declared_block_turn_callbacks(&mut self, declared: &[CardId]) {
        if !self.state.combat_rules.as_ref().is_some_and(|rules| {
            rules
                .turn_callbacks
                .iter()
                .any(|row| row.event == TurnCallbackEvent::AnyCreatureBlocks)
        }) {
            return;
        }
        // A creature can be assigned to more than one attacker in the same
        // declaration. Record one event for that exact blocker.
        for (index, &id) in declared.iter().enumerate() {
            if declared[..index].contains(&id) {
                continue;
            }
            let blocker = self.object_ref(id);
            let controller = self.state.objects[id as usize].controller;
            self.queue_matching_turn_callbacks(Some(blocker), Some(controller), |row| {
                row.event == TurnCallbackEvent::AnyCreatureBlocks
            });
        }
    }

    pub(super) fn damaged_creature_turn_callbacks(&mut self, recipient: ObjectRef) {
        let controller = self.state.objects[recipient.card as usize].controller;
        self.queue_matching_turn_callbacks(Some(recipient), Some(controller), |row| {
            row.event == TurnCallbackEvent::OpponentCreatureDealtDamage
                && row.item.controller != controller
        });
    }

    pub(super) fn combat_turn_callback_events(&mut self, events: &[DamageEvent]) {
        let Some(rules) = &self.state.combat_rules else {
            return;
        };
        let mut controlled = false;
        let mut named = false;
        let mut player_targeted = false;
        let mut player_cohorts = false;
        let mut compound_player_cohorts = false;
        let mut player_power = false;
        for row in &rules.turn_callbacks {
            match row.event {
                TurnCallbackEvent::ControlledCreatureCombatDamagePlayerOrPlaneswalker => {
                    controlled = true;
                }
                TurnCallbackEvent::NamedCreatureCombatDamagePlayer(_) => named = true,
                TurnCallbackEvent::ControlledCreatureCombatDamagePlayerCohort(keywords) => {
                    player_cohorts = true;
                    compound_player_cohorts |=
                        keywords != Keywords::NONE && !keywords.is_single_keyword();
                }
                TurnCallbackEvent::ControlledCreatureCombatDamagePlayer(_)
                | TurnCallbackEvent::ControlledCreatureCombatDamageAnyPlayer => {
                    player_targeted = true;
                }
                TurnCallbackEvent::ControlledCreatureCombatDamagePlayerPowerAtMost(_) => {
                    player_power = true;
                }
                _ => {}
            }
        }
        if player_cohorts {
            // Each occupied cell has an actual combat hit by this controller
            // on this player. Its union also answers individual keyword tests.
            let mut keywords_by_pair = [[None::<Keywords>; 2]; 2];
            let mut hits_by_pair: [[Vec<Keywords>; 2]; 2] = Default::default();
            for event in events {
                #[cfg(feature = "test-support")]
                COMBAT_COHORT_DAMAGE_ROWS.set(COMBAT_COHORT_DAMAGE_ROWS.get().saturating_add(1));
                let Target::Player(player) = event.target else {
                    continue;
                };
                if !event.combat
                    || event.amount <= 0
                    || !event.source.facts.battlefield
                    || !event.source.facts.is_creature()
                {
                    continue;
                }
                let controller = event.source.controller.index();
                let recipient = player.index();
                let keywords = event.source.keywords;
                let union = &mut keywords_by_pair[controller][recipient];
                *union = Some(union.map_or(keywords, |prior| prior.union(keywords)));
                if compound_player_cohorts {
                    hits_by_pair[controller][recipient].push(keywords);
                }
            }
            for player in [self.state.active, self.state.active.other()] {
                let mut combined = std::collections::BTreeMap::new();
                self.queue_matching_turn_callbacks(None, Some(player), |row| {
                    let TurnCallbackEvent::ControlledCreatureCombatDamagePlayerCohort(required) =
                        row.event
                    else {
                        return false;
                    };
                    let controller = row.item.controller.index();
                    let recipient = player.index();
                    if !keywords_by_pair[controller][recipient]
                        .is_some_and(|keywords| keywords.contains(required))
                    {
                        return false;
                    }
                    if required == Keywords::NONE || required.is_single_keyword() {
                        return true;
                    }
                    // For a conjunction, the same creature must have every
                    // required keyword. Share that test among identical callbacks.
                    *combined.entry((controller, required)).or_insert_with(|| {
                        hits_by_pair[controller][recipient].iter().any(|keywords| {
                            #[cfg(feature = "test-support")]
                            COMBAT_COHORT_DAMAGE_ROWS
                                .set(COMBAT_COHORT_DAMAGE_ROWS.get().saturating_add(1));
                            keywords.contains(required)
                        })
                    })
                });
            }
        }
        if player_power {
            self.power_qualified_combat_player_callbacks(events);
        }
        if !controlled && !named && !player_targeted {
            return;
        }
        let hits: std::collections::BTreeSet<_> = events
            .iter()
            .filter(|event| {
                event.amount > 0
                    && event.combat
                    && event.source.facts.battlefield
                    && event.source.facts.is_creature()
                    && self.is_player_or_planeswalker_damage(event)
            })
            .map(|event| {
                (
                    event.source.controller,
                    event.source.reference,
                    event.target,
                )
            })
            .collect();
        for (controller, object, recipient) in hits {
            let name = (named
                && matches!(recipient, Target::Player(_))
                && self.on_battlefield(object.card)
                && self.object_ref(object.card) == object)
                .then(|| self.object_name(object.card));
            self.queue_matching_turn_callbacks(Some(object), None, |row| match row.event {
                TurnCallbackEvent::ControlledCreatureCombatDamagePlayerOrPlaneswalker => {
                    row.item.controller == controller
                }
                TurnCallbackEvent::NamedCreatureCombatDamagePlayer(chosen) => {
                    name.is_some_and(|name| chosen.matches(name))
                }
                TurnCallbackEvent::ControlledCreatureCombatDamageAnyPlayer => {
                    row.item.controller == controller && matches!(recipient, Target::Player(_))
                }
                TurnCallbackEvent::ControlledCreatureCombatDamagePlayer(player) => {
                    row.item.controller == controller && recipient == Target::Player(player)
                }
                _ => false,
            });
        }
    }

    fn power_qualified_combat_player_callbacks(&mut self, events: &[DamageEvent]) {
        let hits: std::collections::BTreeMap<_, _> = events
            .iter()
            .filter_map(|event| {
                let Target::Player(recipient) = event.target else {
                    return None;
                };
                (event.combat && event.amount > 0 && event.source.facts.battlefield)
                    .then_some(((event.source.reference, recipient), &event.source))
            })
            .collect();
        for ((dealer, recipient), source) in hits {
            // Life changes and other simultaneous damage results can change
            // effective power. Sample before SBAs, never at trigger resolution.
            let (controller, power) =
                if self.on_battlefield(dealer.card) && self.object_ref(dealer.card) == dealer {
                    if !self.is_creature(dealer.card) {
                        continue;
                    }
                    (
                        self.state.objects[dealer.card as usize].controller,
                        self.stats(dealer.card).power,
                    )
                } else if source.facts.is_creature() {
                    (source.controller, source.facts.power)
                } else {
                    continue;
                };
            self.queue_matching_turn_callbacks(Some(dealer), Some(recipient), |row| {
                row.item.controller == controller
                    && matches!(
                        row.event,
                        TurnCallbackEvent::ControlledCreatureCombatDamagePlayerPowerAtMost(maximum)
                            if power <= i128::from(maximum)
                    )
            });
        }
    }
    pub(super) fn schedule_turn_callback(
        &mut self,
        item: &SpellView,
        event: TurnCallbackEvent,
        ability: u16,
        once: bool,
        expiry: Option<TurnCallbackExpiry>,
    ) {
        self.schedule_turn_callback_referencing(item, event, ability, once, expiry, None);
    }

    pub(super) fn schedule_turn_callback_referencing(
        &mut self,
        item: &SpellView,
        event: TurnCallbackEvent,
        ability: u16,
        once: bool,
        expiry: Option<TurnCallbackExpiry>,
        reference: Option<ObjectRef>,
    ) {
        let mut names = Vec::new();
        if event == TurnCallbackEvent::FirstCastWithLinkedName {
            names = self.linked_card_names(item);
            if names.is_empty()
                || self
                    .state
                    .turn_event_history
                    .as_ref()
                    .is_some_and(|history| {
                        history.cast_names.iter().any(|&(caster, spell)| {
                            caster == item.controller
                                && names.iter().any(|name| name.matches(spell))
                        })
                    })
            {
                return;
            }
        }
        let mut packet = item.clone();
        packet.id = self.next_stack_id();
        packet.kind = StackKind::TriggeredAbility { ability };
        packet.targets.clear();
        packet.clear_initiating_event_references();
        packet.refer_objects(reference);
        packet.target_type_slots = None;
        packet.mode = None;
        packet.cast = None;
        packet.is_copy = false;
        packet.related_stack = None;
        packet.reflexive_subject = None;
        packet.entering_object = None;
        packet.additional_triggers = 0;
        self.state
            .combat_rules
            .get_or_insert_with(Default::default)
            .turn_callbacks
            .push(TurnCallbackView {
                event,
                once,
                names,
                expiry,
                item: packet,
            });
    }
    pub(super) fn expire_next_turn_callbacks(&mut self) {
        if let Some(rules) = &mut self.state.combat_rules {
            let expiry = Some(TurnCallbackExpiry::EndOfTurn(self.state.turn));
            // This-turn delayed abilities can still see cleanup's state-based
            // actions. The actual turn change removes rows without an expiry.
            rules.turn_callbacks.retain(|row| row.expiry != expiry);
        }
    }

    pub(super) fn queue_cast_turn_callbacks(
        &mut self,
        caster: Player,
        cast: Option<&CastPaymentEvent>,
        spell_subtypes: GrantedSubtypes,
        noncreature: bool,
    ) {
        let spell_name = cast
            .filter(|event| !self.is_face_down(event.object))
            .map(|event| {
                self.copy_recipe(event.object)
                    .and_then(|recipe| recipe.overrides?.name)
                    .unwrap_or_else(|| event.card.name())
            });
        if let Some(name) = spell_name.filter(|name| !name.is_empty()) {
            if cast.is_some_and(|event| {
                event.card.records_approach_cast() && event.card.name() == name
            }) {
                let count = &mut self.state.players[caster.index()].approach_casts;
                *count = (*count + 1).min(2);
            }
            let names = &mut self.turn_event_history_mut().cast_names;
            if !names.contains(&(caster, name)) {
                names.push((caster, name));
            }
        }
        self.queue_turn_callbacks_for_event(
            cast.map(|event| event.object),
            None,
            &[],
            cast,
            |row| {
                row.item.controller == caster
                    && match row.event {
                        TurnCallbackEvent::SpellCast => cast.is_some(),
                        TurnCallbackEvent::SpellCastSubtypeThisTurn(subtype) => {
                            cast.is_some_and(|event| spell_subtypes.has(event.card, subtype))
                        }
                        TurnCallbackEvent::InstantSorceryCastThisTurn => {
                            cast.is_some_and(|event| event.kinds & (4 | 8) != 0)
                        }
                        TurnCallbackEvent::FirstCastWithLinkedName => spell_name
                            .is_some_and(|spell| row.names.iter().any(|name| name.matches(spell))),
                        TurnCallbackEvent::SpellCastManaValueAtLeast(minimum) => {
                            cast.is_some_and(|event| event.mana_value >= minimum)
                        }
                        TurnCallbackEvent::NoncreatureCast => noncreature,
                        _ => false,
                    }
            },
        );
    }

    pub(super) fn entry_turn_callbacks(
        &mut self,
        kinds: u16,
        controller: Player,
        object: ObjectRef,
    ) {
        self.queue_matching_turn_callbacks(Some(object), None, |row| {
            row.item.controller == controller
                && match row.event {
                    TurnCallbackEvent::CreatureEntry => kinds & 1 != 0,
                    TurnCallbackEvent::ControlledPermanentEntry(eligible) => kinds & eligible != 0,
                    _ => false,
                }
        });
    }

    pub(super) fn declared_attack_turn_callbacks(
        &mut self,
        actor: Player,
        declared: &[AttackDeclaration],
    ) {
        let Some(rules) = &self.state.combat_rules else {
            return;
        };
        let mut own_attack = false;
        let mut nontoken_group = false;
        let mut each_attacker = false;
        for row in &rules.turn_callbacks {
            match row.event {
                TurnCallbackEvent::Attack => own_attack |= row.item.controller == actor,
                TurnCallbackEvent::NontokenAttackDeclaration => nontoken_group = true,
                TurnCallbackEvent::AnyCreatureAttacks => each_attacker = true,
                _ => {}
            }
        }
        if own_attack {
            self.queue_matching_turn_callbacks(None, None, |row| {
                row.event == TurnCallbackEvent::Attack && row.item.controller == actor
            });
        }
        if nontoken_group {
            let nontokens: Vec<_> = declared
                .iter()
                .filter(|attack| !self.state.objects[attack.card as usize].is_token())
                .map(|attack| self.object_ref(attack.card))
                .collect();
            if !nontokens.is_empty() {
                self.queue_turn_callbacks_with_subjects(None, Some(actor), &nontokens, |row| {
                    row.event == TurnCallbackEvent::NontokenAttackDeclaration
                });
            }
        }
        if each_attacker {
            for attack in declared {
                self.queue_matching_turn_callbacks(
                    Some(self.object_ref(attack.card)),
                    Some(actor),
                    |row| row.event == TurnCallbackEvent::AnyCreatureAttacks,
                );
            }
        }
    }
    fn queue_matching_turn_callbacks(
        &mut self,
        object: Option<ObjectRef>,
        event_player: Option<Player>,
        matches: impl FnMut(&TurnCallbackView) -> bool,
    ) {
        self.queue_turn_callbacks_with_subjects(object, event_player, &[], matches);
    }
    fn queue_turn_callbacks_with_subjects(
        &mut self,
        object: Option<ObjectRef>,
        event_player: Option<Player>,
        cohort: &[ObjectRef],
        matches: impl FnMut(&TurnCallbackView) -> bool,
    ) {
        self.queue_turn_callbacks_for_event(object, event_player, cohort, None, matches);
    }

    fn queue_turn_callbacks_for_event(
        &mut self,
        object: Option<ObjectRef>,
        event_player: Option<Player>,
        cohort: &[ObjectRef],
        cast_event: Option<&CastPaymentEvent>,
        mut matches: impl FnMut(&TurnCallbackView) -> bool,
    ) {
        let Some(rules) = self.state.combat_rules.as_mut() else {
            return;
        };
        let mut ready = Vec::new();
        rules.turn_callbacks.retain(|row| {
            if !matches(row) {
                return true;
            }
            ready.push((row.event, row.item.clone()));
            !row.once
        });
        for (event, mut item) in ready {
            item.id = self.next_stack_id();
            item.entering_object = object;
            item.event_player = event_player.or(item.event_player);
            if matches!(event, TurnCallbackEvent::SpellCastSubtypeThisTurn(_)) {
                item.cast_event = cast_event.copied().map(Box::new);
            }
            if let Some((&first, others)) = cohort.split_first() {
                item.reflexive_subject = Some(Box::new(ReflexiveSubjectView {
                    object: first,
                    action: false,
                    additional_objects: others.to_vec(),
                }));
            }
            if matches!(
                event,
                TurnCallbackEvent::AnyCreatureBlocks
                    | TurnCallbackEvent::OpponentCreatureDealtDamage
            ) && let (Some(object), Some(controller)) = (object, event_player)
            {
                item.set_event_object(EventObjectView {
                    object,
                    facts: EventObjectFacts::Controller(controller),
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                });
            }
            self.state.pending_triggers.push(item);
        }
    }
    pub(super) fn capture_turn_callback_source_departure(&mut self, before: &ObjectView) {
        self.capture_turn_callback_source_departures(|object| {
            (object == before.reference).then_some(before)
        });
    }

    pub(super) fn capture_turn_callback_source_departures<'a>(
        &mut self,
        departing: impl Fn(ObjectRef) -> Option<&'a ObjectView>,
    ) {
        if let Some(rules) = &mut self.state.combat_rules {
            for row in &mut rules.turn_callbacks {
                legality_work::source_departure_witness_rows(1);
                let item = &mut row.item;
                if let Some(before) = item.source.and_then(|source| departing(source.object)) {
                    item.source.as_mut().or_rollback("object source").facts =
                        DamageFacts::from_view(before);
                    item.source_keywords = before.keywords;
                    item.source_tapped = before.tapped;
                    item.source_attachment = before.attached_to;
                    item.source_attached_player = before.attached_to_player;
                    item.refresh_counter_quantities(|kind| before.counters.get(kind));
                }
            }
        }
    }
    pub(super) fn allow_attack_without_defender(&mut self, object: ObjectRef) {
        if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
            return;
        }
        let rules = self.state.combat_rules.get_or_insert_with(Default::default);
        rules
            .attack_without_defender
            .retain(|r| r.card != object.card || *r == object);
        if !rules.attack_without_defender.contains(&object) {
            rules.attack_without_defender.push(object);
        }
    }
}
