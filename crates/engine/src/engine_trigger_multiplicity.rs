//! Extra trigger instances freeze at the same characteristic boundary as their
//! source view, then expand only after callers finish capturing event metadata.
use super::*;
use crate::cards::{AdditionalTriggerScope, StaticAbilityFragment};
use ability_world::CharacteristicWorld;

#[cfg(feature = "test-support")]
thread_local! {
    static ATTACK_MULTIPLIER_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_attack_multiplier_rows() -> usize {
        ATTACK_MULTIPLIER_ROWS.replace(0)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct TriggerMultiplicityState {
    providers: legality_work::Rows<CardId>,
    incarnation_uses: Option<SharedVec<IncarnationTriggerUse>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TriggerMultiplicityState {
    pub(super) fn providers(game: &Game) -> &[CardId] {
        game.state
            .trigger_multiplicity
            .as_deref()
            .map_or(&[], |state| &state.providers)
    }

    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.providers.len() * std::mem::size_of::<CardId>()
            + self.incarnation_uses.as_ref().map_or(0, |uses| {
                std::mem::size_of::<Vec<IncarnationTriggerUse>>()
                    + uses.len() * std::mem::size_of::<IncarnationTriggerUse>()
            })
    }
}
fn modifies_trigger_count(card: Card) -> bool {
    card.static_fragments().any(|fragment| {
        matches!(
            fragment,
            StaticAbilityFragment::AdditionalTriggers { .. }
                | StaticAbilityFragment::CreatureDeathTriggerSuppression
        )
    })
}

#[derive(Clone, Copy)]
enum TriggerCause<'a> {
    Ordinary(Option<i128>),
    LifeGain(Player),
    Attack,
    Entry(&'a [ObjectRef]),
    CreatureDeath,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn additional_triggers<W: CharacteristicWorld + ?Sized>(
    query: &characteristic_query::CharacteristicQuery<'_, W>,
    id: CardId,
) -> usize {
    additional_triggers_for_event(query, id, TriggerCause::Ordinary(None))
}

pub(super) fn additional_triggers_with_power<W: CharacteristicWorld + ?Sized>(
    query: &characteristic_query::CharacteristicQuery<'_, W>,
    id: CardId,
    power: i128,
) -> usize {
    additional_triggers_for_event(query, id, TriggerCause::Ordinary(Some(power)))
}
pub(super) fn additional_life_gain_triggers<W: CharacteristicWorld + ?Sized>(
    query: &characteristic_query::CharacteristicQuery<'_, W>,
    id: CardId,
    player: Player,
) -> usize {
    additional_triggers_for_event(query, id, TriggerCause::LifeGain(player))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn additional_attack_triggers<W: CharacteristicWorld + ?Sized>(
    query: &characteristic_query::CharacteristicQuery<'_, W>,
    id: CardId,
) -> usize {
    additional_triggers_for_event(query, id, TriggerCause::Attack)
}
pub(super) fn additional_creature_death_triggers<W: CharacteristicWorld + ?Sized>(
    query: &characteristic_query::CharacteristicQuery<'_, W>,
    id: CardId,
) -> usize {
    additional_triggers_for_event(query, id, TriggerCause::CreatureDeath)
}
fn additional_triggers_for_event<W: CharacteristicWorld + ?Sized>(
    query: &characteristic_query::CharacteristicQuery<'_, W>,
    id: CardId,
    cause: TriggerCause<'_>,
) -> usize {
    let providers = query.trigger_multiplier_sources();
    #[cfg(feature = "test-support")]
    if matches!(cause, TriggerCause::Attack) {
        ATTACK_MULTIPLIER_ROWS.set(ATTACK_MULTIPLIER_ROWS.get().saturating_add(providers.len()));
    }
    let linked = if matches!(cause, TriggerCause::Ordinary(_)) {
        query.roles().map_or(0, |roles| {
            roles
                .source_linked_effects
                .iter()
                .filter(|row| {
                    row.kind == SourceLinkedEffectKind::DoubleRecipientTriggersWhileSourceTapped
                        && row.recipient == query.reference(id)
                        && source_linked_effects::active(query, row)
                })
                .count()
        })
    } else {
        0
    };
    if providers.is_empty() {
        return linked;
    }
    let recipient = query.object(id);
    let emblem = matches!(cause, TriggerCause::CreatureDeath)
        && recipient.zone == Zone::Command
        && recipient.card.is_emblem();
    if recipient.zone != Zone::Battlefield && !emblem {
        return 0;
    }
    let mut extra = linked;
    let mut power = match cause {
        TriggerCause::Ordinary(power) => power,
        _ => None,
    };
    // Each trigger has its own exact entrant cohort and recipient controller.
    // Qualify the cohort once, and only when an active subtype provider asks.
    let entry_creature_types = std::cell::LazyCell::new(|| {
        let TriggerCause::Entry(entrants) = cause else {
            unreachable!("entry trigger cause")
        };
        let mut types = subtypes::CreatureTypeSet::default();
        for &entrant in entrants {
            let permanent = query.object(entrant.card);
            if permanent.zone == Zone::Battlefield
                && permanent.controller == recipient.controller
                && query.reference(entrant.card) == entrant
            {
                types.union(
                    query
                        .subtypes(entrant.card)
                        .creature_type_set(permanent.card),
                );
            }
        }
        types
    });
    for &provider in providers {
        let object = query.object(provider);
        if object.zone != Zone::Battlefield {
            continue;
        }
        for fragment in object.card.static_fragments() {
            let StaticAbilityFragment::AdditionalTriggers { scope, condition } = *fragment else {
                continue;
            };
            let matches_event = match scope {
                AdditionalTriggerScope::ControlledPermanentAttack => {
                    matches!(cause, TriggerCause::Attack)
                }
                AdditionalTriggerScope::ControlledPermanentLifeGain => {
                    matches!(cause, TriggerCause::LifeGain(_))
                }
                AdditionalTriggerScope::ControlledPermanentEntry
                | AdditionalTriggerScope::ControlledLandEntry
                | AdditionalTriggerScope::ControlledLandOrSubtypeEntry(_)
                | AdditionalTriggerScope::ControlledCreatureTypeEntry(_) => {
                    matches!(cause, TriggerCause::Entry(_))
                }
                AdditionalTriggerScope::ControlledPermanentCreatureDeath
                | AdditionalTriggerScope::EquippedCreatureAndOwnedEmblemDeath => {
                    matches!(cause, TriggerCause::CreatureDeath)
                }
                // The source view carries all ordinary extras into event
                // dispatch. Entry, attack and death add only their own scopes.
                _ => matches!(cause, TriggerCause::Ordinary(_)),
            };
            if !matches_event {
                continue;
            }
            if query.value(condition, provider) == 0
                || !query.continuous_fragment_available(provider, |f| {
                    matches!(
                        f,
                        StaticAbilityFragment::AdditionalTriggers { scope: s, condition: c }
                            if *s == scope && *c == condition
                    )
                })
            {
                continue;
            }
            let applies = match scope {
                AdditionalTriggerScope::ControlledSubtype(subtype)
                | AdditionalTriggerScope::OtherControlledSubtype(subtype)
                | AdditionalTriggerScope::ControlledCreatureSubtype(subtype) => {
                    recipient.controller == object.controller
                        && (!matches!(scope, AdditionalTriggerScope::OtherControlledSubtype(_))
                            || provider != id)
                        && query.subtypes(id).has(recipient.card, subtype)
                        && (!matches!(scope, AdditionalTriggerScope::ControlledCreatureSubtype(_))
                            || query.kinds(id) & 1 != 0)
                }
                AdditionalTriggerScope::ControlledCreaturePowerAtMost(maximum) => {
                    recipient.controller == object.controller
                        && query.kinds(id) & 1 != 0
                        && *power.get_or_insert_with(|| query.stats(id).power) <= maximum
                }
                AdditionalTriggerScope::ControlledLegendaryCreature => {
                    recipient.controller == object.controller
                        && query.kinds(id) & 1 != 0
                        && query.legendary(id)
                }
                AdditionalTriggerScope::OtherControlledCreatureOfChosenType => {
                    id != provider
                        && recipient.controller == object.controller
                        && query.kinds(id) & 1 != 0
                        && matches!(
                            query.entry_value(query.reference(provider)),
                            Some(EntryChoiceValue::CreatureType(kind))
                                if query.subtypes(id).has(recipient.card, kind.name())
                        )
                }
                AdditionalTriggerScope::ControlledPermanent
                | AdditionalTriggerScope::ControlledPermanentAttack
                | AdditionalTriggerScope::ControlledPermanentEntry => {
                    recipient.controller == object.controller
                }
                AdditionalTriggerScope::ControlledPermanentCreatureDeath => {
                    recipient.zone == Zone::Battlefield && recipient.controller == object.controller
                }
                AdditionalTriggerScope::ControlledPermanentLifeGain => {
                    matches!(cause, TriggerCause::LifeGain(player) if player == object.controller)
                        && recipient.controller == object.controller
                }
                AdditionalTriggerScope::EquippedCreature => {
                    query.is_equipment(provider) && query.attached(query.reference(provider), id)
                }
                AdditionalTriggerScope::SourceAndAttachedEquipment => {
                    let equipped = |equipment| {
                        query.object(equipment).attached_to == Some(query.reference(provider))
                            && query.is_equipment(equipment)
                            && query.attached(query.reference(equipment), provider)
                    };
                    if id == provider {
                        (0..query.state.objects.len())
                            .any(|equipment| equipped(equipment as CardId))
                    } else {
                        equipped(id)
                    }
                }
                AdditionalTriggerScope::EquippedCreatureAndOwnedEmblemDeath => {
                    object.attached_to.is_some_and(|bearer| {
                        let source = query.reference(provider);
                        (query.reference(id) == bearer
                            || (emblem && query.object(bearer.card).controller == recipient.owner))
                            && query.is_equipment(provider)
                            && query.attached(source, bearer.card)
                            && query.equipped_death_multiplier_available(bearer.card, source)
                    })
                }
                AdditionalTriggerScope::ControlledLandEntry => {
                    let TriggerCause::Entry(entrants) = cause else {
                        unreachable!("entry trigger cause")
                    };
                    recipient.controller == object.controller
                        && entrants.iter().any(|&entrant| {
                            query.object(entrant.card).zone == Zone::Battlefield
                                && query.reference(entrant.card) == entrant
                                && query.kinds(entrant.card) & 2 != 0
                        })
                }
                AdditionalTriggerScope::ControlledCreatureTypeEntry(subtype) => {
                    recipient.controller == object.controller
                        && entry_creature_types.contains_type(subtype)
                }
                AdditionalTriggerScope::ControlledLandOrSubtypeEntry(subtype) => {
                    let TriggerCause::Entry(entrants) = cause else {
                        unreachable!("entry trigger cause")
                    };
                    recipient.controller == object.controller
                        && entrants.iter().any(|&entrant| {
                            let entrant_object = query.object(entrant.card);
                            entrant_object.zone == Zone::Battlefield
                                && query.reference(entrant.card) == entrant
                                && entrant_object.controller == object.controller
                                && (query.kinds(entrant.card) & 2 != 0
                                    || query
                                        .subtypes(entrant.card)
                                        .has(entrant_object.card, subtype))
                        })
                }
            };
            if applies {
                extra = extra
                    .checked_add(1)
                    .capacity("trigger multiplicity exhausted");
            }
        }
    }
    extra
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn creature_death_triggers_suppressed(&self) -> bool {
        TriggerMultiplicityState::providers(self).iter().any(|&id| {
            self.active_rule_fragment(id, |fragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::CreatureDeathTriggerSuppression
                )
            })
        })
    }
    pub(super) fn register_trigger_multiplier_source(&mut self, id: CardId) {
        let card = self.state.objects[id as usize].card;
        if !modifies_trigger_count(card) && !card.has_opponent_entry_trigger_prohibition() {
            return;
        }
        let state = self
            .state
            .trigger_multiplicity
            .get_or_insert_with(Default::default);
        if !state.providers.contains(&id) {
            state.providers.push(id);
        }
    }
    pub(super) fn forget_trigger_multiplier_source(&mut self, id: CardId) {
        if let Some(state) = &mut self.state.trigger_multiplicity {
            state.providers.retain(|&provider| provider != id);
            if state.providers.is_empty() && state.incarnation_uses.is_none() {
                self.state.trigger_multiplicity = None;
            }
        }
    }
    pub(super) fn record_incarnation_trigger_use(&mut self, used: IncarnationTriggerUse) -> bool {
        let uses = self
            .state
            .trigger_multiplicity
            .get_or_insert_with(Default::default)
            .incarnation_uses
            .get_or_insert_with(SharedVec::default);
        if uses.contains(&used) {
            return false;
        }
        uses.push(used);
        true
    }

    pub(super) fn incarnation_trigger_uses(&self) -> Vec<IncarnationTriggerUse> {
        self.state
            .trigger_multiplicity
            .as_ref()
            .and_then(|state| state.incarnation_uses.as_ref())
            .into_iter()
            .flat_map(|uses| uses.iter().copied())
            .filter(|used| current_incarnation(&self.state.objects, used.source))
            .collect()
    }

    pub(super) fn prune_incarnation_trigger_uses(&mut self) {
        if let Some(state) = &mut self.state.trigger_multiplicity
            && let Some(uses) = &mut state.incarnation_uses
            && uses
                .iter()
                .any(|used| !current_incarnation(&self.state.objects, used.source))
        {
            // Retain pre-departure uses until all events in the turn have
            // been dispatched, including triggers using frozen source views.
            uses.retain(|used| current_incarnation(&self.state.objects, used.source));
            if uses.is_empty() {
                state.incarnation_uses = None;
                if state.providers.is_empty() {
                    self.state.trigger_multiplicity = None;
                }
            }
        }
    }

    pub(super) fn add_entry_trigger_multiplicity(
        &mut self,
        source: &ObjectView,
        entrants: &[ObjectRef],
        rules: &entry_batch_triggers::EntryTriggerRules,
    ) {
        if source.zone != Zone::Battlefield {
            return;
        }
        let additional = rules.extra_artifact_or_creature_triggers(source, entrants);
        self.add_event_trigger_multiplicity(additional);
        if !TriggerMultiplicityState::providers(self).is_empty() {
            let extra = additional_triggers_for_event(
                &self.characteristic_query(),
                source.id,
                TriggerCause::Entry(entrants),
            );
            self.add_event_trigger_multiplicity(extra);
        }
    }

    pub(super) fn add_event_trigger_multiplicity(&mut self, extra: usize) {
        if extra == 0 {
            return;
        }
        let packet = self
            .state
            .pending_triggers
            .last_mut()
            .or_rollback("queued event trigger");
        let StackKind::TriggeredAbility { ability } = packet.kind else {
            unreachable!("event trigger kind")
        };
        if packet.trigger_definition().triggers()[usize::from(ability)]
            .condition
            .trigger_limit()
            .is_some()
        {
            return;
        }
        packet.additional_triggers = packet
            .additional_triggers
            .checked_add(extra)
            .capacity("trigger multiplicity exhausted");
    }

    pub(super) fn expand_trigger_multiplicity(&mut self) {
        if !self
            .state
            .pending_triggers
            .iter()
            .any(|item| item.additional_triggers != 0)
        {
            return;
        }
        if auto_tap::limits::active() {
            auto_tap::limits::hand_off();
        }
        let originals = std::mem::take(&mut self.state.pending_triggers);
        // A single counter event can contribute a full counter quantity of
        // independently targetable triggers. Reject unrepresentable batches
        // before assigning any of their identities or cloning the packets.
        let total = originals
            .iter()
            .try_fold(originals.len(), |n, item| {
                n.checked_add(item.additional_triggers)
            })
            .capacity("trigger count exhausted");
        self.state
            .pending_triggers
            .try_reserve(total)
            .capacity("trigger batch allocation exhausted");
        for mut item in originals {
            let extra = std::mem::take(&mut item.additional_triggers);
            for _ in 0..extra {
                let mut additional = item.clone();
                additional.id = self.next_stack_id();
                debug_assert!(!additional.is_copy);
                self.state.pending_triggers.push(additional);
            }
            self.state.pending_triggers.push(item);
        }
    }
}

fn current_incarnation(objects: &legality_work::object_store::Table, source: ObjectRef) -> bool {
    objects
        .get(source.card as usize)
        .is_some_and(|object| object.generation == source.generation)
}
