//! Battlefield leave observers use the exact pre-event source and recipient.
use super::*;
use crate::cards::{
    DepartureCounters, DepartureFilter, DepartureRule, DepartureSubject, TriggeredAbility,
};
use std::sync::Arc;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ChosenCreatureLinkView {
    pub source: ObjectRef,
    pub definition: Card,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<u64>,
    pub chosen: ObjectRef,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DepartureObserver {
    source: ObjectView,
    chosen_creature: Option<ObjectRef>,
    blockers: Vec<ObjectRef>,
    death_grants: Vec<(usize, ObjectView, AttachmentTriggerView)>,
    greatest_opposing_power: Option<i128>,
}

fn is_attachment_death_trigger(ability: &TriggeredAbility) -> bool {
    ability.condition.is_granted()
        && matches!(
            ability.condition.event(),
            TriggerCondition::SelfDies | TriggerCondition::CreatureDies { .. }
        )
}

pub(super) trait CreatureDeath {
    fn matches_creature_death(self, source: &ObjectView, before: &ObjectView) -> bool;
}

impl CreatureDeath for TriggerCondition {
    fn matches_creature_death(self, source: &ObjectView, before: &ObjectView) -> bool {
        let Self::CreatureDies {
            relation,
            other,
            nontoken,
            subtype,
        } = self
        else {
            return false;
        };
        before.is_creature()
            && relation.matches(source.controller, before.controller)
            && (!other || source.reference != before.reference)
            && (!nontoken || !before.is_token())
            && subtype.is_none_or(|subtype| before.has_subtype(subtype))
    }
}

pub(super) trait DepartureMatch {
    fn from_legacy(filter: DepartureFilter) -> Self;
    fn matches(self, source: &ObjectView, event: &ZoneChange) -> bool;
}

impl DepartureMatch for DepartureRule {
    fn from_legacy(filter: DepartureFilter) -> Self {
        Self {
            kinds: filter.kinds,
            relation: filter.relation,
            subject: if filter.other {
                DepartureSubject::Other
            } else {
                DepartureSubject::Any
            },
            destinations: if filter.graveyard_only {
                &[Zone::Graveyard]
            } else {
                &[]
            },
            counters: filter.counters,
            ..Self::ANY
        }
    }

    fn matches(self, source: &ObjectView, event: &ZoneChange) -> bool {
        if !self.destinations.is_empty() && !self.destinations.contains(&event.destination) {
            return false;
        }
        if self.face_down && !event.was_face_down {
            return false;
        }
        let before = &event.before;
        let counters_match = match self.counters {
            DepartureCounters::Unrestricted => true,
            DepartureCounters::Any => before.counters.has_any(),
            DepartureCounters::Kind(kind) => before.counters.get(kind) != 0,
        };
        if !counters_match {
            return false;
        }
        if self.subject == DepartureSubject::SelfOrOtherMatching
            && source.reference == before.reference
        {
            return true;
        }
        let related = match self.relation {
            CastRelation::You => source.controller == before.controller,
            CastRelation::Opponent => source.controller != before.controller,
            CastRelation::Any => true,
        };
        let subject_matches = match self.subject {
            DepartureSubject::Any | DepartureSubject::SelfOrOtherMatching => true,
            DepartureSubject::Other => source.reference != before.reference,
            DepartureSubject::EnchantedOrEquipped { other } => {
                before.enchanted_or_equipped && (!other || source.reference != before.reference)
            }
            DepartureSubject::Enchanted { by_you } => event
                .battlefield_departure_observers
                .as_ref()
                .and_then(|group| group.aura_counts.get(&before.reference))
                .is_some_and(|counts| !by_you || counts[source.controller.index()] != 0),
            DepartureSubject::AttachedToSource => source.attached_to == Some(before.reference),
            DepartureSubject::HistoricAttachedToSource => {
                source.attached_to == Some(before.reference)
                    && crate::cards::historic(
                        before.kinds,
                        || before.is_legendary(),
                        |subtype| before.has_subtype(subtype),
                    )
            }
            DepartureSubject::AuraOrEquipment => {
                before.has_subtype("Aura") || before.has_subtype("Equipment")
            }
            DepartureSubject::Token => before.is_token(),
            DepartureSubject::OwnedBySourceController => source.controller == before.owner,
            DepartureSubject::SelfOnly => source.reference == before.reference,
        };
        related
            && subject_matches
            && before.keywords.contains(self.keywords)
            && (!self.nontoken || !before.is_token())
            && (!self.modified || before.modified)
            && (self.kinds == 0 || before.kinds & self.kinds != 0)
            && before.kinds & self.excluded_kinds == 0
            && self
                .subtype
                .is_none_or(|subtype| before.has_subtype(subtype))
            && self
                .minimum_power
                .is_none_or(|power| before.is_creature() && before.power >= i128::from(power))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Debug, PartialEq, Eq)]
pub(super) struct DepartureObservers {
    suppress_creature_deaths: bool,
    sources: Vec<DepartureObserver>,
    general_sources: Vec<usize>,
    attachment_sources: Vec<Option<(ObjectRef, Vec<usize>)>>,
    mana_values: Vec<(ObjectRef, u64)>,
    equipped_creatures: Vec<(ObjectRef, Vec<ObjectRef>)>,
    aura_counts: std::collections::BTreeMap<ObjectRef, [u32; 2]>,
}

impl ZoneChange {
    /// Death and leave triggers look back to the world before the entire
    /// simultaneous departure. Sacrifice and other causes remain observable.
    pub(super) fn death_triggers_suppressed(&self) -> bool {
        self.is_creature_death()
            && self
                .battlefield_departure_observers
                .as_ref()
                .is_some_and(|observers| observers.suppress_creature_deaths)
    }
}

impl DepartureObservers {
    fn for_departure(&self, object: ObjectRef) -> impl Iterator<Item = &DepartureObserver> {
        let mut general = self.general_sources.iter().peekable();
        let mut attachments = self
            .attachment_sources
            .get(object.card as usize)
            .and_then(Option::as_ref)
            .filter(|(host, _)| *host == object)
            .map_or(&[][..], |(_, sources)| sources.as_slice())
            .iter()
            .peekable();
        // Merge the two subsequences in the original death-source order.
        std::iter::from_fn(move || {
            let index = match (general.peek(), attachments.peek()) {
                (Some(a), Some(b)) if a < b => general.next(),
                (_, Some(_)) => attachments.next(),
                _ => general.next(),
            }?;
            Some(&self.sources[*index])
        })
    }

    pub(super) fn mana_value(&self, object: ObjectRef) -> Option<u64> {
        self.mana_values
            .iter()
            .find_map(|&(reference, value)| (object == reference).then_some(value))
    }
}

impl Game {
    pub(super) fn finish_chosen_creature(&mut self, chosen: Option<ObjectRef>, stats: Stats) {
        let item = &self.state.active_resolution().item;
        let source = item
            .source
            .or_rollback("linked creature choice source")
            .object;
        let recipients = self.player_creature_recipients(PlayerSet::Each, item);
        if let Some(chosen) = chosen
            && self.on_battlefield(source.card)
            && self.object_ref(source.card) == source
        {
            let definition = item.trigger_definition();
            let origin = item.source_ability_origin;
            let links = &mut self
                .state
                .roles
                .get_or_insert_default()
                .chosen_creature_links;
            if let Some(link) = links.iter_mut().find(|link| {
                link.source == source && link.definition == definition && link.origin == origin
            }) {
                link.chosen = chosen;
            } else {
                links.push(ChosenCreatureLinkView {
                    source,
                    definition,
                    origin,
                    chosen,
                });
            }
        }
        for id in recipients {
            let reference = self.object_ref(id);
            if reference != source && Some(reference) != chosen {
                self.state.objects[id as usize].growth += stats;
            }
        }
    }

    pub(super) fn live_blockers_of(&self, attacker: CardId) -> Vec<CardId> {
        self.state
            .blocks
            .iter()
            .filter_map(|&(blocker, blocked)| {
                (blocked == attacker && self.on_battlefield(blocker) && self.is_creature(blocker))
                    .then_some(blocker)
            })
            .collect()
    }

    pub(super) fn freeze_battlefield_departure_observers(
        &self,
        departing: impl IntoIterator<Item = ObjectRef>,
    ) -> Option<Arc<DepartureObservers>> {
        let mut greatest_power = None;
        let query = std::cell::OnceCell::new();
        let mut general_sources = Vec::new();
        let mut attachment_sources = Vec::new();
        let mut next_source = 0;
        let sources: Vec<_> = self
            .state
            .death_sources
            .iter()
            .copied()
            .filter_map(|id| {
                let object = &self.state.objects[id as usize];
                if object.zone != Zone::Battlefield {
                    return None;
                }
                let chosen_creature = if self.has_trigger(id, |ability| {
                    ability.condition.event() == TriggerCondition::ChosenCreatureLeaves
                }) {
                    let source = self.object_ref(id);
                    self.state.roles.as_ref().and_then(|roles| {
                        roles.chosen_creature_links.iter().find_map(|link| {
                            (link.source == source
                                && link.definition == object.card
                                && link.origin == self.copy_ability_origin(source))
                            .then_some(link.chosen)
                        })
                    })
                } else {
                    None
                };
                let observes_greatest_power = self.has_trigger(id, |ability| {
                    ability.condition.event() == TriggerCondition::OpponentHighestPowerCreatureDies
                });
                let greatest_opposing_power = observes_greatest_power
                    .then(|| {
                        greatest_power.get_or_insert_with(|| {
                            let mut power: [Option<i128>; 2] = [None; 2];
                            let query = self.characteristic_query();
                            for (id, creature) in self.state.objects.iter().enumerate() {
                                let id = id as CardId;
                                if creature.zone == Zone::Battlefield
                                    && ability_world::CharacteristicWorld::kinds(&query, id) & 1
                                        != 0
                                {
                                    let candidate = query.stats(id).power;
                                    let highest = &mut power[creature.controller.index()];
                                    *highest =
                                        Some(highest.map_or(candidate, |old| old.max(candidate)));
                                }
                            }
                            power
                        })[object.controller.other().index()]
                    })
                    .flatten();
                let has_attachment_grant = object.attached_to.is_some()
                    && object
                        .card
                        .triggers()
                        .iter()
                        .any(is_attachment_death_trigger);
                let observes_granted_creature_deaths = self.has_trigger(id, |ability| {
                    ability.condition.is_granted()
                        && matches!(
                            ability.condition.event(),
                            TriggerCondition::CreatureDies { .. }
                        )
                });
                let general = has_attachment_grant
                    || observes_granted_creature_deaths
                    || chosen_creature.is_some()
                    || observes_greatest_power
                    || self.has_trigger(id, |ability| {
                        matches!(
                            ability.condition.event(),
                            TriggerCondition::CreatureBlockingSourceDies
                                | TriggerCondition::PermanentLeaves(_)
                                | TriggerCondition::BattlefieldDeparture(_)
                                | TriggerCondition::BattlefieldDepartureBatch(_)
                                | TriggerCondition::SelfOrControlledPermanentDies(_)
                                | TriggerCondition::OtherControlledEquippedCreatureAttacksOrDies
                        )
                    });
                if general {
                    general_sources.push(next_source);
                } else {
                    let host = object.attached_to.filter(|host| {
                        self.on_battlefield(host.card) && self.object_ref(host.card) == *host
                    })?;
                    if !self.has_trigger(id, |ability| {
                        ability.condition.event()
                            == TriggerCondition::SelfBecomesUnattachedFromPermanent
                    }) {
                        return None;
                    }
                    if attachment_sources.is_empty() {
                        attachment_sources = legality_work::table(None, self.state.objects.len());
                    }
                    let (_, entries) = attachment_sources[host.card as usize]
                        .get_or_insert_with(|| (host, Vec::new()));
                    entries.push(next_source);
                }
                next_source += 1;
                Some({
                    let source = self.object_view(id);
                    let blockers = if source.attacking
                        && self.has_trigger(id, |ability| {
                            ability.condition.event()
                                == TriggerCondition::CreatureBlockingSourceDies
                        }) {
                        self.live_blockers_of(id)
                            .into_iter()
                            .map(|card| self.object_ref(card))
                            .collect()
                    } else {
                        Vec::new()
                    };
                    let mut death_grants = if has_attachment_grant {
                        let world = query.get_or_init(|| self.characteristic_query());
                        object
                            .card
                            .triggers()
                            .iter()
                            .enumerate()
                            .filter_map(|(index, ability)| {
                                if !is_attachment_death_trigger(ability) {
                                    return None;
                                }
                                let (recipient, grants) =
                                    Self::departure_attachment_trigger_source(
                                        world, &source, index,
                                    )?;
                                Some(
                                    grants
                                        .into_iter()
                                        .map(move |grant| (index, recipient.clone(), grant)),
                                )
                            })
                            .flatten()
                            .collect()
                    } else {
                        Vec::new()
                    };
                    if observes_granted_creature_deaths {
                        let world = query.get_or_init(|| self.characteristic_query());
                        let context = AttachmentTriggerView {
                            grantor: source.reference,
                            granting_card: source.card,
                            recipient: source.reference,
                            defender: None,
                            static_origin: None,
                            granted: true,
                            origin: source.copied_grant_origin(),
                        };
                        death_grants.extend(
                            world
                                .indexed_static_triggers(context, None)
                                .into_iter()
                                .filter_map(|grant| {
                                    let slot = usize::from(grant.static_origin?.ability);
                                    let condition = grant.granting_card.triggers()[slot].condition;
                                    (condition.is_granted()
                                        && matches!(
                                            condition.event(),
                                            TriggerCondition::CreatureDies { .. }
                                        ))
                                    .then(|| (slot, source.clone(), grant))
                                }),
                        );
                    }
                    DepartureObserver {
                        source,
                        chosen_creature,
                        greatest_opposing_power,
                        blockers,
                        death_grants,
                    }
                })
            })
            .collect();
        let delayed = self
            .state
            .delayed_target_events
            .as_deref()
            .map_or(&[][..], |rows| rows.as_slice());
        let delayed_mana = delayed
            .iter()
            .any(DelayedTargetTriggerView::reads_departure_mana_value);
        let suppress_creature_deaths = self.creature_death_triggers_suppressed();
        if sources.is_empty() && !delayed_mana && !suppress_creature_deaths {
            return None;
        }
        let reads_mana_value = sources.iter().any(|observer| {
            observer.source.trigger_templates().any(|(_, trigger)| {
                matches!(
                    trigger.condition.event(),
                    TriggerCondition::BattlefieldDeparture(_)
                        | TriggerCondition::BattlefieldDepartureBatch(_)
                ) && (trigger.targets.reads_event_mana_value()
                    || trigger
                        .program
                        .contains(&Instruction::ReturnGraveyardCreatureBelowDepartureManaValue))
            })
        });
        // Capture the entire attachment relation before moving any member of
        // the batch. This includes Auras and observers leaving simultaneously.
        let mut aura_counts = std::collections::BTreeMap::new();
        if sources.iter().any(|observer| {
            observer.source.trigger_templates().any(|(_, trigger)| {
                matches!(trigger.condition.event(),
                    TriggerCondition::BattlefieldDeparture(rule)
                    | TriggerCondition::BattlefieldDepartureBatch(rule)
                    if matches!(rule.subject, DepartureSubject::Enchanted { .. }))
            })
        }) {
            for &id in &self.state.attachment_sources {
                let aura = &self.state.objects[id as usize];
                if aura.zone == Zone::Battlefield
                    && let Some(recipient) = aura.attached_to
                    && ability_world::CharacteristicWorld::is_aura(self, id)
                {
                    aura_counts.entry(recipient).or_insert([0u32; 2])[aura.controller.index()] += 1;
                }
            }
        }
        let reads_equipment = sources.iter().any(|observer| {
            observer.source.trigger_templates().any(|(_, trigger)| {
                trigger.condition.event()
                    == TriggerCondition::OtherControlledEquippedCreatureAttacksOrDies
            })
        });
        let mut mana_values = Vec::new();
        let mut equipped_creatures = Vec::new();
        if reads_mana_value || reads_equipment || delayed_mana {
            for object in departing {
                if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
                    continue;
                }
                if reads_mana_value
                    || delayed_mana
                        && delayed
                            .iter()
                            .any(|row| row.subject == object && row.reads_departure_mana_value())
                {
                    mana_values.push((object, self.object_mana_value(object.card)));
                }
                if reads_equipment && self.is_creature(object.card) {
                    let equipment: Vec<_> = self.source_equipment_refs(object).collect();
                    if !equipment.is_empty() {
                        equipped_creatures.push((object, equipment));
                    }
                }
            }
        }
        if sources.is_empty() && mana_values.is_empty() && !suppress_creature_deaths {
            return None;
        }
        Some(Arc::new(DepartureObservers {
            suppress_creature_deaths,
            sources,
            general_sources,
            attachment_sources,
            mana_values,
            equipped_creatures,
            aura_counts,
        }))
    }

    pub(super) fn battlefield_departure_triggers(&mut self, event: &ZoneChange) {
        let Some(sources) = &event.battlefield_departure_observers else {
            return;
        };
        let before = &event.before;
        let equipment = sources
            .equipped_creatures
            .iter()
            .find_map(|(subject, equipment)| (*subject == before.reference).then_some(equipment));
        for observer in sources.for_departure(before.reference) {
            legality_work::departure_observer_rows(1);
            let source = &observer.source;
            if source.attached_to == Some(before.reference)
                && self.on_battlefield(source.id)
                && self.object_ref(source.id) == source.reference
                && self.state.objects[source.id as usize].attached_to == source.attached_to
                && source.trigger_templates().any(|(_, trigger)| {
                    trigger.condition.event()
                        == TriggerCondition::SelfBecomesUnattachedFromPermanent
                })
            {
                self.queue_self_detachment_triggers(source, before.reference);
                self.unattach_with_event(source.reference, false);
            }
            if event.destination == Zone::Graveyard {
                for (index, recipient, grant) in &observer.death_grants {
                    let ability = &grant.granting_card.triggers()[*index];
                    let matches = match ability.condition.event() {
                        TriggerCondition::SelfDies => recipient.reference == before.reference,
                        condition => condition.matches_creature_death(recipient, before),
                    };
                    if matches
                        && self.queue_zone_trigger_from(
                            recipient,
                            *index,
                            event,
                            Some(Box::new(*grant)),
                        )
                    {
                        self.capture_battlefield_departure_facts(event, ability.program);
                    }
                }
            }
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event()
                    == TriggerCondition::OtherControlledEquippedCreatureAttacksOrDies
                {
                    if let Some(equipment) = equipment
                        && event.is_creature_death()
                        && source.reference != before.reference
                        && source.controller == before.controller
                        && self.queue_zone_trigger(source, index, event)
                    {
                        self.state.pending_trigger_mut().set_event_object(
                            EventObjectView::with_attached_equipment(
                                before.reference,
                                equipment.clone(),
                            ),
                        );
                    }
                    continue;
                }
                let matched = match ability.condition.event() {
                    TriggerCondition::PermanentLeaves(filter) => {
                        DepartureRule::from_legacy(filter).matches(source, event)
                    }
                    TriggerCondition::BattlefieldDeparture(rule) => rule.matches(source, event),
                    TriggerCondition::CreatureBlockingSourceDies => {
                        event.is_creature_death() && observer.blockers.contains(&before.reference)
                    }
                    TriggerCondition::OpponentHighestPowerCreatureDies => {
                        event.destination == Zone::Graveyard
                            && before.controller != source.controller
                            && before.is_creature()
                            && Some(before.power) == observer.greatest_opposing_power
                    }
                    TriggerCondition::SelfOrControlledPermanentDies(kinds) => {
                        event.destination == Zone::Graveyard
                            && (source.reference == before.reference
                                || (source.controller == before.controller
                                    && before.kinds & kinds != 0))
                    }
                    TriggerCondition::ChosenCreatureLeaves => {
                        observer.chosen_creature == Some(before.reference)
                    }
                    _ => false,
                };
                if matched && self.queue_zone_trigger(source, index, event) {
                    if ability.condition.event() == TriggerCondition::CreatureBlockingSourceDies {
                        self.state.pending_trigger_mut().event_player = Some(before.controller);
                    }
                    self.capture_battlefield_departure_facts(event, ability.program);
                }
            }
        }
    }

    pub(super) fn battlefield_departure_batch_triggers(&mut self, events: &[ZoneChange]) {
        let mut dispatched: Vec<&Arc<DepartureObservers>> = Vec::new();
        for observers in events
            .iter()
            .filter_map(|event| event.battlefield_departure_observers.as_ref())
        {
            // A combined report may contain moves with different pre-event worlds.
            if dispatched.iter().any(|group| Arc::ptr_eq(group, observers)) {
                continue;
            }
            dispatched.push(observers);

            for &index in &observers.general_sources {
                let source = &observers.sources[index].source;
                for (index, ability) in source.trigger_templates() {
                    let TriggerCondition::BattlefieldDepartureBatch(rule) =
                        ability.condition.event()
                    else {
                        continue;
                    };
                    let mut matching = events.iter().filter(|event| {
                        event.moved
                            && event.before.zone == Zone::Battlefield
                            && event
                                .battlefield_departure_observers
                                .as_ref()
                                .is_some_and(|group| Arc::ptr_eq(group, observers))
                            && !event.death_triggers_suppressed()
                            && rule.matches(source, event)
                    });
                    let Some(first) = matching.next() else {
                        continue;
                    };
                    if !self.queue_zone_trigger(source, index, first) {
                        continue;
                    }
                    let mut includes_death = first.is_creature_death();
                    let packet = self.state.pending_trigger_mut();
                    for event in matching {
                        includes_death |= event.is_creature_death();
                        packet.refer_zone_event(event);
                    }
                    if includes_death && !first.is_creature_death() {
                        self.add_event_trigger_multiplicity(
                            source.additional_creature_death_triggers,
                        );
                    }
                }
            }
        }
    }

    pub(super) fn capture_battlefield_departure_facts(
        &mut self,
        event: &ZoneChange,
        program: &[Instruction],
    ) {
        self.capture_primary_battlefield_departure_facts(event, program);
        self.bind_event_subtype_lki(&event.before, Some(event.after), program);
    }

    fn capture_primary_battlefield_departure_facts(
        &mut self,
        event: &ZoneChange,
        program: &[Instruction],
    ) {
        if program.contains(&Instruction::PutDeathEventOnLibraryBottom)
            || program.iter().any(|instruction| {
                matches!(
                    instruction,
                    Instruction::ExileTopLibraryRemember {
                        players: PlayerSet::DepartureOwner,
                        ..
                    }
                )
            })
        {
            self.capture_departure_quantities(event);
            return;
        }
        if self.capture_token_entry_departure_facts(event, program) {
            return;
        }
        let facts = if program.iter().any(|op| {
            matches!(
                op,
                Instruction::DrawScaled(_, AmountValue::DeathEventControlledAuras)
            )
        }) {
            let counts = event
                .battlefield_departure_observers
                .as_ref()
                .and_then(|group| group.aura_counts.get(&event.before.reference))
                .copied()
                .unwrap_or_default();
            EventObjectFacts::DepartureAuras(counts)
        } else if program.contains(&Instruction::SearchCreatureBelowDepartureManaValueTapped)
            || program.contains(&Instruction::ReturnGraveyardCreatureBelowDepartureManaValue)
        {
            EventObjectFacts::DepartureManaValue(event.granted_departure_mana_value)
        } else if event.destination == Zone::Graveyard
            && event.was_card
            && program.contains(&Instruction::ReturnDepartedPermanentFaceDown)
        {
            if let Some(cards) = &event.merged_after {
                EventObjectFacts::MergedGraveyardArrivals(cards.as_ref().clone())
            } else {
                EventObjectFacts::DepartureArrival(event.after)
            }
        } else if program.iter().any(|instruction| {
            matches!(
                instruction,
                Instruction::ExileDeathCounterTotalUntilNextEnd
                    | Instruction::PutEventCountersOnTargets
                    | Instruction::PutEventCounters { .. }
                    | Instruction::CreateTokensScaled {
                        amount: AmountValue::DepartureCounterCount(_),
                        ..
                    }
                    | Instruction::CreateTokensForScaled {
                        amount: AmountValue::DepartureCounterCount(_),
                        ..
                    }
                    | Instruction::CreateTokensWithSourceDeparture {
                        amount: AmountValue::DepartureCounterCount(_),
                        ..
                    }
            )
        }) {
            EventObjectFacts::DeathCounters(event.before.counters.clone())
        } else if event.sacrificed_by.is_some()
            && program.iter().any(|instruction| {
                matches!(
                    instruction,
                    Instruction::ExileTopLibraryRemember {
                        amount: AmountValue::SacrificeEventManaValue,
                        ..
                    }
                )
            })
        {
            EventObjectFacts::DepartureManaValue(event.granted_departure_mana_value)
        } else if self.state.pending_triggers.last().is_some_and(|packet| {
            packet.triggered_ability().condition.event()
                == TriggerCondition::CreatureDiesWithPowerGreaterThanSource
        }) || program.iter().any(|instruction| {
            matches!(
                instruction,
                Instruction::GainLifeScaled(
                    _,
                    AmountValue::DeathEventToughness | AmountValue::DeathEventPower
                ) | Instruction::MayPayControllerLifeScaled {
                    amount: AmountValue::DeathEventPower,
                    ..
                } | Instruction::IfAmountAtLeast {
                    value: AmountValue::DeathEventPower | AmountValue::DeathEventToughness,
                    ..
                } | Instruction::DrawScaled(_, AmountValue::DeathEventPower)
                    | Instruction::DamageScaled(AmountValue::DeathEventPower)
                    | Instruction::DamageAllTargetsScaled(AmountValue::DeathEventPower)
                    | Instruction::Mill(_, MillAmount::Amount(AmountValue::DeathEventPower))
                    | Instruction::DamageRememberPlayersScaled(AmountValue::DeathEventPower)
                    | Instruction::PutCountersScaled {
                        amount: AmountValue::DeathEventPower | AmountValue::DeathPowerAboveSource,
                        ..
                    }
                    | Instruction::ExileTopChoosePlayScaled {
                        amount: AmountValue::DeathEventPower,
                        ..
                    }
            ) || matches!(instruction, Instruction::SelectLibraryTo(effect)
                if effect.sampled_amounts().any(|amount| amount == AmountValue::DeathEventPower))
        }) {
            EventObjectFacts::CreatureComparison(CreatureComparisonFacts::from_view(&event.before))
        } else {
            return;
        };
        self.bind_battlefield_departure_facts(event, facts);
    }

    pub(super) fn capture_token_entry_departure_facts(
        &mut self,
        event: &ZoneChange,
        program: &[Instruction],
    ) -> bool {
        if !program.iter().any(|instruction| {
            instruction.reads_token_entry_counter_amount(|amount| {
                matches!(
                    amount,
                    AmountValue::DepartureCounterCount(_)
                        | AmountValue::DeathEventCounterTotal
                        | AmountValue::DeathEventPower
                        | AmountValue::DeathEventToughness
                        | AmountValue::SacrificeEventManaValue
                )
            })
        }) {
            return false;
        }
        self.capture_departure_quantities(event);
        true
    }

    fn capture_departure_quantities(&mut self, event: &ZoneChange) {
        let arrival =
            (event.destination == Zone::Graveyard && event.was_card).then_some(event.after);
        let facts =
            EventObjectFacts::DepartureQuantities(Box::new(event_objects::DepartureQuantities {
                creature: CreatureComparisonFacts::from_view(&event.before),
                owner: event.before.owner,
                counters: event.before.counters.clone(),
                mana_value: event.granted_departure_mana_value,
                sacrificed: event.sacrificed_by.is_some(),
                arrival,
                graveyard_companion: arrival
                    .and_then(|arrival| event.objects_after().find(|&object| object != arrival)),
                merged_arrivals: arrival
                    .and(event.merged_after.as_deref())
                    .cloned()
                    .unwrap_or_default(),
            }));
        self.bind_battlefield_departure_facts(event, facts);
    }

    fn bind_battlefield_departure_facts(&mut self, event: &ZoneChange, facts: EventObjectFacts) {
        self.state
            .pending_trigger_mut()
            .set_event_object(EventObjectView {
                object: event.before.reference,
                facts,
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            });
    }
}
