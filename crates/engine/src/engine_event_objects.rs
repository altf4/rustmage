//! Owned untargeted event objects, distinct from the source of their ability.
use super::*;
use crate::cards::EndureRecipient;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CreatureComparisonFacts {
    pub creature: bool,
    pub power: i128,
    pub toughness: i128,
    pub(super) controller: Player,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CreatureComparisonFacts {
    pub(super) fn from_view(view: &ObjectView) -> Self {
        Self {
            creature: view.is_creature(),
            power: view.power,
            toughness: view.toughness,
            controller: view.controller,
        }
    }
    pub(super) fn has_greater_power_than(self, other: Self) -> bool {
        let power = if self.creature { self.power } else { 0 };
        let other_power = if other.creature { other.power } else { 0 };
        power > other_power
    }
    pub(super) fn greater_than(self, other: Self) -> bool {
        self.creature
            && other.creature
            && (self.power > other.power || self.toughness > other.toughness)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DepartureQuantities {
    pub(super) creature: CreatureComparisonFacts,
    pub(super) owner: Player,
    pub(super) counters: Counters,
    pub(super) mana_value: u64,
    pub(super) sacrificed: bool,
    pub(super) arrival: Option<ObjectRef>,
    pub(super) graveyard_companion: Option<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) merged_arrivals: Vec<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum EventObjectFacts {
    /// Immutable pre-death multiset; never refreshed from a live/new incarnation.
    DeathCounters(Counters),
    /// A copy may be controlled by the other player, so retain both pre-event counts.
    DepartureAuras([u32; 2]),
    /// Signed sum of the triggering creatures' power as they last existed.
    DeathBatchPower(i128),
    /// Refresh at departure for a program that reads the exact permanent at resolution.
    CounterTotal(u128),
    /// Identity only; no private or unused event characteristics are captured.
    Identity,
    /// Exact physical cards that reached a graveyard in this discard event.
    DiscardGraveyardArrivals(Vec<ObjectRef>),
    /// The exact permanent selected by the source's as-entry ability.
    EntryChosenPermanent,
    /// Owner of the library that supplied this exact permanent or its actual cast.
    LibraryEntryOwner(Player),
    /// The other physical card from one melded permanent's actual death.
    GraveyardCompanion(ObjectRef),
    MergedGraveyardArrivals(Vec<ObjectRef>),
    DamageActor(DamageSource),
    /// Exact source characteristics frozen when the source dealt the damage.
    DamageActorAtEvent(DamageSource),
    UntapStepCount(u64),
    ManaAbilityOutput(u64),
    /// Frozen amount this exact event object dealt in one simultaneous damage event.
    DamageDealt {
        amount: u128,
    },
    /// Portion of the simultaneous damage beyond this exact recipient's lethal threshold.
    ExcessDamage {
        amount: u128,
    },
    /// Frozen total actually prevented by one effect in a simultaneous damage batch.
    CountersRemovedByPrevention {
        kind: CounterKind,
        amount: u128,
    },
    DamagePrevented {
        amount: u128,
    },
    /// The event object's primary and semantic references are its combat damage contributors.
    CombatDamageCohort {
        battle: Option<ObjectRef>,
        amount: u128,
    },
    /// The departed attacker, its exact last defender, and a planeswalker's controller in LKI.
    DefenderAttackDepartures(Vec<(ObjectRef, CombatDefender, Option<Player>)>),
    /// Exact combat blockers as the attacked creature last existed on the battlefield.
    BlockersAtSourceDeparture(Vec<ObjectRef>),
    /// Frozen amount of one counter kind placed in the triggering event.
    CountersPlaced {
        amount: u64,
    },
    /// Actual counters placed on all qualifying recipients in this event.
    CounterPlacementGroup {
        amount: u128,
    },
    CountersRemoved {
        amount: u64,
    },
    DepartureManaValue(u64),
    /// Frozen quantities from the same battlefield incarnation for a composed amount.
    DepartureQuantities(Box<DepartureQuantities>),
    /// The actual spell face and its latest subtypes in the stack incarnation.
    CastSpellSubtypes {
        card: Card,
        subtypes: GrantedSubtypes,
    },
    /// The spell face and mana value, including X, at its cast or copying event.
    InstantSorcerySpell {
        card: Card,
        mana_value: u64,
    },
    DepartureArrival(ObjectRef),
    RevealedCreatureType(crate::cards::CreatureType),
    /// The live entrant's value, refreshed immediately before it departs.
    BattlefieldManaValue(u64),
    /// Current or last-known public battlefield name of an exact entrant.
    BattlefieldName(&'static str),
    /// The event subject's exact Equipment at its last battlefield departure.
    AttachedEquipment(Vec<ObjectRef>),
    /// Copiable values of the hand card publicly revealed by this draw trigger.
    RevealedDraw(CopyRecipe),
    DiscardedManaValue(u64),
    /// Frozen threshold of the completed discovery, independent of its result.
    DiscoverAmount(u64),
    /// Current or last-known controller of an exact untargeted object.
    Controller(Player),
    /// Exact untargeted entrant's current or latest battlefield copiable values.
    Copiable(CopyRecipe),
    /// Copiable battlefield values and exact additional graveyard arrival of a melded death.
    DeathCopy(Box<DeathCopyFacts>),
    CopiableGroup(Vec<EntryBatchCopyView>),
    CreatureComparison(CreatureComparisonFacts),
    /// Current or last-known signed power of a creature chosen for a cost.
    ChosenCostCreaturePower(i128),
    /// Exact revealed hand card and its current or last-known signed power.
    RevealedCostCreature {
        card: Card,
        power: i128,
    },
    /// One paid battlefield exile can yield multiple physical cards.
    LinkedExileCost(Vec<ObjectRef>),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DeathCopyFacts {
    pub recipe: CopyRecipe,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_counters: Option<(CounterKind, u64)>,
    pub companion: Option<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub merged_arrivals: Vec<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EventObjectFacts {
    pub(super) fn departure_counters(&self) -> Option<&Counters> {
        match self {
            Self::DeathCounters(counters) => Some(counters),
            Self::DepartureQuantities(facts) => Some(&facts.counters),
            _ => None,
        }
    }

    pub(super) fn departure_creature(&self) -> Option<CreatureComparisonFacts> {
        match self {
            Self::CreatureComparison(facts) => Some(*facts),
            Self::DepartureQuantities(facts) => Some(facts.creature),
            _ => None,
        }
    }

    pub(super) fn departure_mana_value(&self) -> Option<u64> {
        match self {
            Self::DepartureManaValue(value) => Some(*value),
            Self::DepartureQuantities(facts) => Some(facts.mana_value),
            _ => None,
        }
    }

    pub(super) fn sacrifice_mana_value(&self) -> Option<u64> {
        match self {
            Self::DepartureQuantities(facts) if !facts.sacrificed => None,
            _ => self.departure_mana_value(),
        }
    }

    pub(super) fn departure_arrival(&self) -> Option<ObjectRef> {
        match self {
            Self::DepartureArrival(object) => Some(*object),
            Self::DepartureQuantities(facts) => facts.arrival,
            _ => None,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EventObjectView {
    pub object: ObjectRef,
    pub facts: EventObjectFacts,
    /// Exact objects semantically named by the event/condition/effect.  Sparse
    /// and cold; never inferred from incidental frozen implementation fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[allow(
        clippy::box_collection,
        reason = "Cold semantic groups retain one pointer in the existing event packet"
    )]
    pub semantic_objects: Option<Box<Vec<DamageSourceRef>>>,
    /// Last-known type of an untargeted conniver when it leaves or phases out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conniver_creature: Option<bool>,
    /// Opt-in last-known characteristics for a later subtype condition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtype_lki: Option<DamageFacts>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EventObjectView {
    pub(super) fn refers_to_object(&self, object: ObjectRef) -> bool {
        self.object == object
            || self
                .semantic_objects
                .as_ref()
                .is_some_and(|rows| rows.contains(&DamageSourceRef::Object(object)))
    }

    pub(super) fn with_attached_equipment(object: ObjectRef, equipment: Vec<ObjectRef>) -> Self {
        Self {
            object,
            facts: EventObjectFacts::AttachedEquipment(equipment),
            semantic_objects: None,
            conniver_creature: None,
            subtype_lki: None,
        }
    }

    pub(super) fn graveyard_objects(&self) -> impl Iterator<Item = ObjectRef> {
        let (object, companion, arrivals): (_, _, &[_]) = match &self.facts {
            EventObjectFacts::DiscardGraveyardArrivals(arrivals)
            | EventObjectFacts::MergedGraveyardArrivals(arrivals) => (None, None, arrivals),
            EventObjectFacts::GraveyardCompanion(object) => (Some(self.object), Some(*object), &[]),
            EventObjectFacts::DeathCopy(facts) if !facts.merged_arrivals.is_empty() => {
                (None, None, &facts.merged_arrivals)
            }
            EventObjectFacts::DeathCopy(facts) => (Some(self.object), facts.companion, &[]),
            EventObjectFacts::DepartureQuantities(facts) if !facts.merged_arrivals.is_empty() => {
                (None, None, &facts.merged_arrivals)
            }
            EventObjectFacts::DepartureQuantities(facts) => (
                Some(facts.arrival.unwrap_or(self.object)),
                facts.graveyard_companion,
                &[],
            ),
            _ => (Some(self.object), None, &[]),
        };
        object
            .into_iter()
            .chain(companion)
            .chain(arrivals.iter().copied())
    }

    pub(super) fn target_mana_value<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
    ) -> Option<u64> {
        match self.facts {
            EventObjectFacts::BattlefieldManaValue(last_value) => {
                if world.reference(self.object.card) == self.object
                    && world.object(self.object.card).zone == Zone::Battlefield
                {
                    Some(world.mana_value(self.object.card))
                } else {
                    Some(last_value)
                }
            }
            _ => self.facts.departure_mana_value(),
        }
    }

    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.semantic_objects.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<DamageSourceRef>>()
                    + rows.len() * std::mem::size_of::<DamageSourceRef>()
            })
            + match &self.facts {
                EventObjectFacts::DeathCounters(counters) => counters.owned_bytes(),
                EventObjectFacts::DepartureQuantities(facts) => {
                    std::mem::size_of::<DepartureQuantities>()
                        + facts.counters.owned_bytes()
                        + std::mem::size_of_val(facts.merged_arrivals.as_slice())
                }
                EventObjectFacts::CopiableGroup(rows) => {
                    rows.len() * std::mem::size_of::<EntryBatchCopyView>()
                }
                EventObjectFacts::AttachedEquipment(equipment) => {
                    equipment.len() * std::mem::size_of::<ObjectRef>()
                }
                EventObjectFacts::BlockersAtSourceDeparture(arrivals)
                | EventObjectFacts::MergedGraveyardArrivals(arrivals)
                | EventObjectFacts::LinkedExileCost(arrivals)
                | EventObjectFacts::DiscardGraveyardArrivals(arrivals) => {
                    arrivals.len() * std::mem::size_of::<ObjectRef>()
                }
                EventObjectFacts::DefenderAttackDepartures(rows) => {
                    rows.len() * std::mem::size_of::<(ObjectRef, CombatDefender, Option<Player>)>()
                }
                EventObjectFacts::DeathCopy(facts) => {
                    std::mem::size_of::<DeathCopyFacts>()
                        + std::mem::size_of_val(facts.merged_arrivals.as_slice())
                }
                _ => 0,
            }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn semantic_stack_reference(&self) -> Option<DamageSourceRef> {
        if self.kind == StackKind::Spell {
            self.source
                .map(|source| DamageSourceRef::Object(source.object))
        } else if let StackKind::ActivatedAbility { ability } = self.kind
            && self
                .source
                .is_some_and(|source| source.card.activation(ability).mana_production().is_some())
        {
            None
        } else {
            Some(DamageSourceRef::StackObject {
                stack_object: self.id,
            })
        }
    }
    /// A newly installed delayed clause is its own ability. Its source remains
    /// exact, but the initiating packet's unrelated event/target data is not a
    /// reference of that new clause. Callers rebind explicitly named subjects.
    pub(super) fn clear_initiating_event_references(&mut self) {
        self.event_object = None;
        self.counter_placement = None;
        self.entering_object = None;
        self.entry_spectacle = false;
        self.entering_explorer = None;
        self.source_move = None;
        self.reflexive_subject = None;
        self.damage_event = None;
        self.damage_received = None;
        self.creature_combat_event = None;
        self.cast_event = None;
        self.cast_creature_subjects = None;
        self.copy_event = None;
        self.manifest_event = None;
        self.crew = None;
    }
    pub(super) fn set_reflexive_action_objects(
        &mut self,
        objects: impl IntoIterator<Item = ObjectRef>,
    ) {
        // The parent still refers to its original event until it finishes.
        if let Some(previous) = self.reflexive_subject.take() {
            self.refer_objects(std::iter::once(previous.object).chain(previous.additional_objects));
        }
        let mut objects = objects.into_iter();
        self.reflexive_subject = objects.next().map(|object| {
            Box::new(ReflexiveSubjectView {
                object,
                action: true,
                additional_objects: objects.collect(),
            })
        });
    }
    pub(super) fn reflexive_action_objects(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        self.reflexive_subject
            .iter()
            .filter(|row| row.action)
            .flat_map(|row| {
                std::iter::once(row.object).chain(row.additional_objects.iter().copied())
            })
    }
    pub(super) fn refer_zone_event(&mut self, event: &ZoneChange) {
        // This helper captures a departure condition. Ordinary ETB dispatch
        // separately captures only its new entrant, not its previous object.
        if matches!(
            event.before.zone,
            Zone::Battlefield | Zone::Stack | Zone::Graveyard | Zone::Exile | Zone::Command
        ) {
            self.refer_objects([event.before.reference]);
        }
        if matches!(
            event.destination,
            Zone::Battlefield | Zone::Stack | Zone::Graveyard | Zone::Exile | Zone::Command
        ) {
            self.refer_objects(event.objects_after());
        }
    }
    pub(super) fn refer_objects(&mut self, objects: impl IntoIterator<Item = ObjectRef>) {
        self.refer_sources(objects.into_iter().map(DamageSourceRef::Object));
    }
    pub(super) fn refer_sources(&mut self, objects: impl IntoIterator<Item = DamageSourceRef>) {
        let key = |r: DamageSourceRef| match r {
            DamageSourceRef::Object(object) => linear::identity(Some(object)),
            DamageSourceRef::StackObject { stack_object } => {
                (1u128 << 127) | u128::from(stack_object)
            }
        };
        let mut seen = linear::IdSet::default();
        if let Some(rows) = self
            .event_object
            .as_ref()
            .and_then(|e| e.semantic_objects.as_ref())
        {
            for &r in legality_work::rows(rows) {
                seen.insert(key(r));
            }
        }
        for object in objects {
            if self.event_object.is_none() {
                let primary = match object {
                    DamageSourceRef::Object(object) => object,
                    DamageSourceRef::StackObject { .. } => {
                        self.source.or_rollback("object-backed event").object
                    }
                };
                self.event_object = Some(Box::new(EventObjectView {
                    object: primary,
                    facts: EventObjectFacts::Identity,
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                }));
            }
            let event = self.event_object.as_mut().or_rollback("event object");
            if object == DamageSourceRef::Object(event.object) {
                continue;
            }
            let rows = event.semantic_objects.get_or_insert_with(Default::default);
            if seen.insert(key(object)) {
                rows.push(object);
            }
        }
    }
    pub(super) fn capture_chosen_cost_creature_departure(&mut self, before: &[&ObjectView]) {
        self.visit_copy_chain_mut(|item| {
            if let Some(event) = &mut item.event_object
                && let Some(view) = before.iter().find(|view| view.reference == event.object)
            {
                let power = match &mut event.facts {
                    EventObjectFacts::ChosenCostCreaturePower(power)
                        if matches!(view.zone, Zone::Battlefield | Zone::Exile) =>
                    {
                        Some(power)
                    }
                    EventObjectFacts::RevealedCostCreature { power, .. }
                        if view.zone == Zone::Hand =>
                    {
                        Some(power)
                    }
                    _ => None,
                };
                if let Some(power) = power {
                    *power = if view.is_creature() { view.power } else { 0 };
                }
            }
        });
    }
    pub(super) fn uses_chosen_cost_power(&self) -> bool {
        self.program().is_some_and(|(_, program)| {
            program.iter().any(|instruction| match instruction {
                Instruction::DamageScaled(amount)
                | Instruction::DamageCreaturesWithKeyword { amount, .. }
                | Instruction::DamageBattlefieldScaled { amount, .. } => {
                    amount.any_leaf(|leaf| leaf == AmountValue::ChosenCostCreaturePower)
                }
                _ => false,
            })
        })
    }
    pub(super) fn bind_cast_spell_subtypes(
        &mut self,
        program: &[Instruction],
        event: CastPaymentEvent,
        subtypes: GrantedSubtypes,
    ) {
        if uses_event_subtype(program) {
            self.set_event_object(EventObjectView {
                object: event.object,
                facts: EventObjectFacts::CastSpellSubtypes {
                    card: event.card,
                    subtypes,
                },
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            });
        }
    }

    pub(super) fn copies_last_equipped_creature(&self) -> bool {
        let StackKind::TriggeredAbility { ability } = self.kind else {
            return false;
        };
        self.trigger_definition()
            .triggers()
            .get(usize::from(ability))
            .is_some_and(|trigger| {
                trigger.program.iter().any(|instruction| {
                    matches!(
                        instruction,
                        Instruction::CreateNonlegendaryEquippedCopyWithKeywords(_)
                    )
                })
            })
    }

    fn record_copiable_equipped_creature(&mut self, object: ObjectRef, recipe: CopyRecipe) {
        if let Some(event) = &mut self.event_object
            && event.object == object
            && let EventObjectFacts::Copiable(saved) = &mut event.facts
        {
            *saved = recipe;
            return;
        }
        self.set_event_object(EventObjectView {
            object,
            facts: EventObjectFacts::Copiable(recipe),
            semantic_objects: None,
            conniver_creature: None,
            subtype_lki: None,
        });
    }

    pub(super) fn set_event_object(&mut self, event: EventObjectView) {
        if let Some(previous) = self.event_object.take() {
            let primary = previous.object;
            let objects = previous.semantic_objects;
            self.event_object = Some(Box::new(event));
            self.refer_objects([primary]);
            self.refer_sources(objects.into_iter().flat_map(|rows| *rows));
        } else {
            self.event_object = Some(Box::new(event));
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn uses_event_subtype(program: &[Instruction]) -> bool {
    linear::instructions(program)
        .any(|instruction| matches!(instruction, Instruction::IfEventObjectSubtype { .. }))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn actor(view: &ObjectView) -> DamageSource {
    DamageSource {
        exile_damaged_if_dies_this_turn: false,
        exile_damaged_creatures_only: false,
        facts: DamageFacts::from_view(view),
        object: view.id,
        reference: view.reference,
        controller: view.controller,
        keywords: view.keywords,
    }
}
#[cfg(feature = "test-support")]
thread_local! {
    static EVENT_DEPARTURE_JOIN_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_event_departure_join_rows() -> usize {
        EVENT_DEPARTURE_JOIN_ROWS.replace(0)
    }
}

#[cfg(feature = "test-support")]
fn record_event_departure_join_rows(rows: usize) {
    EVENT_DEPARTURE_JOIN_ROWS.set(EVENT_DEPARTURE_JOIN_ROWS.get() + rows);
}

fn event_copy_recipe(view: &ObjectView) -> CopyRecipe {
    view.copy_recipe
        .unwrap_or_else(|| CopyRecipe::new(view.card))
}

struct EventDepartureFacts<'a> {
    stats: CreatureComparisonFacts,
    damage: DamageSource,
    recipe: CopyRecipe,
    counters: &'a Counters,
    mana_value: Option<u64>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn event_fact_packets(&self) -> impl Iterator<Item = &SpellView> {
        self.state
            .stack
            .iter()
            .chain(&self.state.pending_triggers)
            .chain(&self.state.ordering_triggers)
            .chain(self.state.resolving.iter().map(|r| &r.item))
            .chain(self.state.announcing.iter().map(|a| &a.item))
            .chain(self.state.activation_payment.iter().map(|p| &p.item))
            .chain(
                self.state
                    .mana_announcement_stack
                    .iter()
                    .flat_map(|s| s.iter())
                    .map(|f| &f.announcement.item),
            )
    }
    fn event_fact_packets_mut(&mut self) -> impl Iterator<Item = &mut SpellView> {
        self.state
            .stack
            .iter_mut()
            .chain(&mut self.state.pending_triggers)
            .chain(&mut self.state.ordering_triggers)
            .chain(self.state.resolving.iter_mut().map(|r| &mut r.item))
            .chain(self.state.announcing.iter_mut().map(|a| &mut a.item))
            .chain(
                self.state
                    .activation_payment
                    .iter_mut()
                    .map(|p| &mut p.item),
            )
            .chain(
                self.state
                    .mana_announcement_stack
                    .iter_mut()
                    .flat_map(|s| s.iter_mut())
                    .map(|f| &mut f.announcement.item),
            )
    }

    /// Phasing makes an object unavailable without changing its zone or incarnation.
    pub(super) fn capture_phased_copy_recipes(&mut self, before: &[&ObjectView]) {
        let recipes: Vec<_> = before
            .iter()
            .filter_map(|view| {
                let object = view.reference;
                self.event_fact_packets()
                    .flat_map(SpellView::with_captured_copies)
                    .filter_map(|packet| packet.event_object.as_ref())
                    .any(|event| {
                        event.object == object
                            && matches!(event.facts, EventObjectFacts::Copiable(_))
                    })
                    .then(|| (object, event_copy_recipe(view)))
            })
            .collect();
        if recipes.is_empty() {
            return;
        }
        for item in self.event_fact_packets_mut() {
            item.visit_with_captured_copies_mut(|packet| {
                if let Some(event) = &mut packet.event_object
                    && let EventObjectFacts::Copiable(saved) = &mut event.facts
                    && let Some((_, recipe)) =
                        recipes.iter().find(|(object, _)| *object == event.object)
                {
                    *saved = *recipe;
                }
            });
        }
    }

    pub(super) fn remember_equipped_copy_before_detachment(
        &mut self,
        source: ObjectRef,
        target: ObjectRef,
    ) {
        if !self.on_battlefield(target.card)
            || self.object_ref(target.card) != target
            || !self
                .event_fact_packets()
                .flat_map(SpellView::with_captured_copies)
                .any(|packet| {
                    packet.source.is_some_and(|origin| origin.object == source)
                        && packet.copies_last_equipped_creature()
                })
        {
            return;
        }
        let recipe = self.copiable_recipe(target);
        for item in self.event_fact_packets_mut() {
            item.visit_with_captured_copies_mut(|packet| {
                if packet.source.is_some_and(|origin| origin.object == source)
                    && packet.copies_last_equipped_creature()
                {
                    packet.record_copiable_equipped_creature(target, recipe);
                }
            });
        }
    }

    /// All callers pass intact pre-move views before committing any moves.
    pub(super) fn capture_event_object_facts<'a>(
        &mut self,
        before: impl IntoIterator<Item = &'a ObjectView>,
    ) {
        let copies_attachment = |packet: &SpellView| {
            let StackKind::TriggeredAbility { ability } = packet.kind else {
                return false;
            };
            packet
                .trigger_definition()
                .triggers()
                .get(usize::from(ability))
                .is_some_and(|trigger| {
                    trigger.program.iter().any(|op| {
                        matches!(
                            op,
                            Instruction::CreateCopyToken {
                                subject: Subject::Attached,
                                ..
                            } | Instruction::CreateCopyTokenWithExceptions {
                                subject: Subject::Attached,
                                ..
                            }
                        )
                    })
                })
        };
        let ordinary = self.event_fact_packets().any(|p| {
            p.with_captured_copies().any(|packet| {
                packet.event_object.is_some()
                    || packet.entering_explorer.is_some()
                    || copies_attachment(packet)
                    || packet.copies_last_equipped_creature()
            }) || p
                .source_quantity_lki
                .as_ref()
                .is_some_and(|q| q.creature_comparison.is_some())
        });
        let cold = self.state.stack_copy_data.is_some()
            || self.state.replacements.is_some()
            || self
                .state
                .entry_batch
                .as_ref()
                .is_some_and(|batch| batch.replacement_resume.is_some())
            || self.state.delayed_returns.is_some()
            || self.state.linked_choices.as_ref().is_some_and(|choices| {
                choices
                    .delayed_steps
                    .iter()
                    .any(delayed_steps::DelayedStep::tracks_departing_equipment)
            });
        let next_entry = !next_entry_copies::rows(self).is_empty();
        if !ordinary && !cold && !next_entry {
            return;
        }
        let before = before.into_iter().collect::<Vec<_>>();
        if next_entry {
            for &view in &before {
                self.capture_next_entry_copy_departure(view);
            }
            if !ordinary && !cold {
                return;
            }
        }
        // An equipped copy also needs the recipient's blueprint if it leaves
        // before the equipment, even if the remaining equipment becomes unattached.
        let equipment_copies: Vec<_> = self
            .event_fact_packets()
            .flat_map(SpellView::with_captured_copies)
            .filter(|packet| packet.copies_last_equipped_creature())
            .filter_map(|packet| {
                let source = packet.source?.object;
                let actual = self.state.objects.get(source.card as usize)?;
                if !self.on_battlefield(source.card) || self.object_ref(source.card) != source {
                    return None;
                }
                let target = actual.attached_to?;
                (before.iter().any(|view| {
                    view.zone == Zone::Battlefield
                        && (view.reference == source || view.reference == target)
                }) && self.on_battlefield(target.card)
                    && self.object_ref(target.card) == target)
                    .then(|| (packet.id, target, self.copiable_recipe(target)))
            })
            .collect();
        if !equipment_copies.is_empty() {
            for item in self.event_fact_packets_mut() {
                item.visit_with_captured_copies_mut(|packet| {
                    if let Some(&(_, object, recipe)) =
                        equipment_copies.iter().find(|row| row.0 == packet.id)
                    {
                        packet.record_copiable_equipped_creature(object, recipe);
                    }
                });
            }
        }
        // A departing Aura uses its last attachment. Bind the exact recipient
        // while the entire pre-move batch is intact, including simultaneous departures.
        let departing_attachments: Vec<_> = self
            .event_fact_packets()
            .flat_map(SpellView::with_captured_copies)
            .filter(|packet| copies_attachment(packet))
            .filter_map(|packet| {
                let source = packet.source?.object;
                let aura = before
                    .iter()
                    .find(|view| view.reference == source && view.zone == Zone::Battlefield)?;
                let target = aura.attached_to?;
                (self.on_battlefield(target.card) && self.object_ref(target.card) == target)
                    .then(|| (packet.id, target, self.copiable_recipe(target)))
            })
            .collect();
        if !departing_attachments.is_empty() {
            for item in self.event_fact_packets_mut() {
                item.visit_with_captured_copies_mut(|packet| {
                    if let Some(&(_, object, recipe)) =
                        departing_attachments.iter().find(|row| row.0 == packet.id)
                    {
                        packet.source_attachment = Some(object);
                        packet.set_event_object(EventObjectView {
                            object,
                            facts: EventObjectFacts::Copiable(recipe),
                            semantic_objects: None,
                            conniver_creature: None,
                            subtype_lki: None,
                        });
                    }
                });
            }
        }
        self.capture_owned_event_object_departures(&before);
        if !ordinary {
            return;
        }
        // An Aura's ETB reads its live attachment or the attachment in its
        // departure LKI. Rebind when a new attachment or the Aura leaves so
        // subsequent moves can refresh the appropriate creature's LKI.
        let attachments: Vec<_> = self
            .event_fact_packets()
            .filter_map(|packet| {
                let source = packet.source?;
                let attached = self.state.objects[source.id as usize].attached_to;
                if attached == packet.source_attachment
                    || !self.on_battlefield(source.id)
                    || self.object_ref(source.id) != source.object
                    || !before.iter().any(|view| {
                        view.reference == source.object || Some(view.reference) == attached
                    })
                    || !packet.program().is_some_and(|(_, program)| {
                        program.iter().any(|instruction| {
                            matches!(
                                instruction,
                                Instruction::AttachedCreaturePowerDamage
                                    | Instruction::AttachedCreaturePowerDamagePlayers(_)
                            )
                        })
                    })
                {
                    return None;
                }
                let actor = attached
                    .filter(|r| self.on_battlefield(r.card) && self.object_ref(r.card) == *r)
                    .map(|r| self.damage_source(r.card));
                Some((packet.id, attached, actor))
            })
            .collect();
        let mut departures = linear::IdIndex::default();
        for (index, view) in legality_work::rows(&before).iter().enumerate() {
            #[cfg(feature = "test-support")]
            record_event_departure_join_rows(1);
            if matches!(view.zone, Zone::Battlefield | Zone::Stack) {
                departures.insert(linear::identity(Some(view.reference)), index);
            }
        }

        // Collect only facts read by the ordinary packets before reattaching
        // Aura witnesses. Other packet stores have already captured their own facts.
        let mut facts = linear::IdMap::<Option<EventDepartureFacts<'_>>>::default();
        for packet in self.event_fact_packets() {
            #[cfg(feature = "test-support")]
            record_event_departure_join_rows(1);
            let comparison = packet
                .source_quantity_lki
                .as_ref()
                .is_some_and(|q| q.creature_comparison.is_some());
            let references = [
                packet.event_object.as_ref().map(|event| event.object),
                packet
                    .source
                    .filter(|_| comparison)
                    .map(|source| source.object),
            ];
            for reference in references.into_iter().flatten() {
                #[cfg(feature = "test-support")]
                record_event_departure_join_rows(1);
                let key = linear::identity(Some(reference));
                if let Some(index) = departures.get(key) {
                    facts.entry(key).get_or_insert_with(|| {
                        let view = before[index];
                        EventDepartureFacts {
                            stats: CreatureComparisonFacts::from_view(view),
                            damage: actor(view),
                            recipe: event_copy_recipe(view),
                            counters: &view.counters,
                            mana_value: (view.zone == Zone::Battlefield)
                                .then(|| self.object_mana_value(view.id)),
                        }
                    });
                }
            }
        }
        if facts.values().is_empty() && attachments.is_empty() {
            return;
        }
        let lookup_facts = |object| {
            #[cfg(feature = "test-support")]
            record_event_departure_join_rows(1);
            facts
                .get(linear::identity(Some(object)))
                .and_then(Option::as_ref)
        };
        for p in self.event_fact_packets_mut() {
            if let Some(&(_, attached, damage)) = attachments.iter().find(|row| row.0 == p.id) {
                p.source_attachment = attached;
                if let (Some(recipient), Some(damage)) = (attached, damage) {
                    p.set_event_object(EventObjectView {
                        object: recipient,
                        facts: EventObjectFacts::DamageActor(damage),
                        semantic_objects: None,
                        conniver_creature: None,
                        subtype_lki: None,
                    });
                }
            }
            if let Some(q) = &mut p.source_quantity_lki
                && q.creature_comparison.is_some()
                && let Some(source) = p.source
                && let Some(snapshot) = lookup_facts(source.object)
            {
                q.creature_comparison = Some(snapshot.stats);
            }
            if let Some(e) = &mut p.event_object
                && let Some(EventDepartureFacts {
                    stats,
                    damage,
                    recipe,
                    counters,
                    mana_value,
                }) = lookup_facts(e.object)
            {
                if e.subtype_lki.is_some() {
                    e.subtype_lki = Some(damage.facts);
                }
                e.facts = match e.facts {
                    EventObjectFacts::GraveyardCompanion(_)
                    | EventObjectFacts::MergedGraveyardArrivals(_)
                    | EventObjectFacts::DiscardGraveyardArrivals(_)
                    | EventObjectFacts::EntryChosenPermanent
                    | EventObjectFacts::DeathCounters(_)
                    | EventObjectFacts::DeathBatchPower(_)
                    | EventObjectFacts::DeathCopy(_)
                    | EventObjectFacts::CopiableGroup(_)
                    | EventObjectFacts::AttachedEquipment(_)
                    | EventObjectFacts::UntapStepCount(_)
                    | EventObjectFacts::ManaAbilityOutput(_)
                    | EventObjectFacts::DamageDealt { .. }
                    | EventObjectFacts::ExcessDamage { .. }
                    | EventObjectFacts::CountersRemovedByPrevention { .. }
                    | EventObjectFacts::DamagePrevented { .. }
                    | EventObjectFacts::DamageActorAtEvent(_)
                    | EventObjectFacts::CombatDamageCohort { .. }
                    | EventObjectFacts::DefenderAttackDepartures(_)
                    | EventObjectFacts::BlockersAtSourceDeparture(_)
                    | EventObjectFacts::DepartureManaValue(_)
                    | EventObjectFacts::DepartureAuras(_)
                    | EventObjectFacts::InstantSorcerySpell { .. }
                    | EventObjectFacts::DepartureQuantities(_)
                    | EventObjectFacts::DepartureArrival(_)
                    | EventObjectFacts::RevealedCreatureType(_)
                    | EventObjectFacts::RevealedDraw(_)
                    | EventObjectFacts::LibraryEntryOwner(_)
                    | EventObjectFacts::DiscardedManaValue(_)
                    | EventObjectFacts::DiscoverAmount(_)
                    | EventObjectFacts::CountersPlaced { .. }
                    | EventObjectFacts::CounterPlacementGroup { .. }
                    | EventObjectFacts::CountersRemoved { .. }
                    | EventObjectFacts::ChosenCostCreaturePower(_)
                    | EventObjectFacts::LinkedExileCost(_)
                    | EventObjectFacts::BattlefieldName(_)
                    | EventObjectFacts::RevealedCostCreature { .. } => {
                        continue;
                    }
                    EventObjectFacts::Controller(_) => {
                        EventObjectFacts::Controller(damage.controller)
                    }
                    EventObjectFacts::BattlefieldManaValue(old) => {
                        EventObjectFacts::BattlefieldManaValue(mana_value.unwrap_or(old))
                    }
                    EventObjectFacts::Identity => EventObjectFacts::Identity,
                    EventObjectFacts::CastSpellSubtypes { .. } => {
                        EventObjectFacts::CastSpellSubtypes {
                            card: damage.facts.card,
                            subtypes: damage.facts.granted_subtypes,
                        }
                    }
                    EventObjectFacts::CounterTotal(_) => {
                        EventObjectFacts::CounterTotal(counters.total())
                    }
                    EventObjectFacts::DamageActor(_) => EventObjectFacts::DamageActor(*damage),
                    EventObjectFacts::Copiable(_) => EventObjectFacts::Copiable(*recipe),
                    EventObjectFacts::CreatureComparison(_) => {
                        EventObjectFacts::CreatureComparison(*stats)
                    }
                };
            }
        }
    }
    pub(super) fn bind_zone_event_mana_value(&mut self, event: &ZoneChange) {
        let (object, facts) = if event.destination == Zone::Battlefield {
            (
                event.after,
                EventObjectFacts::BattlefieldManaValue(self.object_mana_value(event.after.card)),
            )
        } else if event.before.zone == Zone::Battlefield {
            (
                event.before.reference,
                EventObjectFacts::DepartureManaValue(event.granted_departure_mana_value),
            )
        } else {
            return;
        };
        self.state
            .pending_trigger_mut()
            .set_event_object(EventObjectView {
                object,
                facts,
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            });
    }

    /// Programs that connive or endure the exact event object own controller facts.
    /// Other packets retain their existing payload and departure work.
    pub(super) fn bind_entering_conniver(
        &mut self,
        entering: &ObjectView,
        program: &[Instruction],
    ) {
        if program.iter().any(|instruction| {
            matches!(
                instruction,
                Instruction::EnteringPowerDamagePlayers(_) | Instruction::EventObjectPowerDamage
            )
        }) {
            self.state
                .pending_trigger_mut()
                .set_event_object(EventObjectView {
                    object: entering.reference,
                    facts: EventObjectFacts::DamageActor(actor(entering)),
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                });
            return;
        }
        if program.iter().any(|instruction| {
            matches!(
                instruction,
                Instruction::Connive {
                    subject: Subject::Entering,
                    ..
                } | Instruction::ConniveScaled {
                    subject: Subject::Entering,
                    ..
                } | Instruction::EndureScaled {
                    recipient: EndureRecipient::Entering,
                    ..
                }
            )
        }) {
            self.state
                .pending_trigger_mut()
                .set_event_object(EventObjectView {
                    object: entering.reference,
                    facts: EventObjectFacts::Controller(entering.controller),
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                });
        }
    }
    /// Opt in to subtype LKI only for programs that examine their event object.
    pub(super) fn bind_event_subtype_lki(
        &mut self,
        subject: &ObjectView,
        departure_arrival: Option<ObjectRef>,
        program: &[Instruction],
    ) {
        if !uses_event_subtype(program) {
            return;
        }
        let packet = self.state.pending_trigger_mut();
        let facts = DamageFacts::from_view(subject);
        if let Some(event) = &mut packet.event_object {
            assert!(
                event.object == subject.reference || Some(event.object) == departure_arrival,
                "event object identity mismatch"
            );
            event.subtype_lki = Some(facts);
        } else {
            packet.set_event_object(EventObjectView {
                object: subject.reference,
                facts: EventObjectFacts::DamageActor(actor(subject)),
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: Some(facts),
            });
        }
    }
    pub(super) fn event_object_has_subtype(&self, item: &SpellView, subtype: &str) -> bool {
        let Some(event) = &item.event_object else {
            return false;
        };
        let (zone, saved) = match event.facts {
            EventObjectFacts::CastSpellSubtypes { card, subtypes } => {
                (Zone::Stack, subtypes.has(card, subtype))
            }
            _ => (
                Zone::Battlefield,
                event
                    .subtype_lki
                    .is_some_and(|facts| facts.has_subtype(subtype)),
            ),
        };
        if self
            .state
            .objects
            .get(event.object.card as usize)
            .is_some_and(|object| {
                object.zone == zone && object.generation == event.object.generation
            })
        {
            self.has_subtype(event.object.card, subtype)
        } else {
            saved
        }
    }
    pub(super) fn bind_creature_comparison(&mut self, source: &ObjectView, subject: &ObjectView) {
        let p = self.state.pending_trigger_mut();
        let source_facts = p.source_quantity_lki.get_or_insert_with(|| {
            Box::new(SourceQuantityView {
                mutations: None,
                noted_life: None,
                chosen_creature_type: None,
                colors: None,
                power: None,
                toughness: None,
                equipment_count: None,
                aura_or_equipment_count: None,
                attached_equipment: None,
                creature_comparison: None,
                explorer: None,
                source_control_lost: None,
                source_presence_lost: None,
                source_tap_duration_ended: None,
            })
        });
        source_facts.creature_comparison = Some(CreatureComparisonFacts::from_view(source));
        p.set_event_object(EventObjectView {
            object: subject.reference,
            facts: EventObjectFacts::CreatureComparison(CreatureComparisonFacts::from_view(
                subject,
            )),
            semantic_objects: None,
            conniver_creature: None,
            subtype_lki: None,
        });
    }
    pub(super) fn comparison_facts(
        &self,
        reference: ObjectRef,
        saved: CreatureComparisonFacts,
    ) -> CreatureComparisonFacts {
        if self.on_battlefield(reference.card) && self.object_ref(reference.card) == reference {
            let id = reference.card;
            let world = self.characteristic_query();
            let stats = world.stats(id);
            CreatureComparisonFacts {
                creature: ability_world::CharacteristicWorld::kinds(&world, id) & 1 != 0,
                power: stats.power,
                toughness: stats.toughness,
                controller: self.state.objects[id as usize].controller,
            }
        } else {
            saved
        }
    }
    pub(super) fn chosen_cost_power_event(&self, object: ObjectRef) -> EventObjectView {
        let view = self.object_view(object.card);
        let power = if view.is_creature() { view.power } else { 0 };
        let facts = if view.zone == Zone::Hand {
            EventObjectFacts::RevealedCostCreature {
                card: view.card,
                power,
            }
        } else {
            EventObjectFacts::ChosenCostCreaturePower(power)
        };
        EventObjectView {
            object,
            facts,
            semantic_objects: None,
            conniver_creature: None,
            subtype_lki: None,
        }
    }
    pub(super) fn chosen_cost_creature_power(&self, item: &SpellView) -> i128 {
        let Some(event) = item.event_object.as_ref() else {
            return 0;
        };
        let zone = self.state.objects[event.object.card as usize].zone;
        let (saved, still_expected) = match event.facts {
            EventObjectFacts::ChosenCostCreaturePower(power) => {
                (power, matches!(zone, Zone::Battlefield | Zone::Exile))
            }
            EventObjectFacts::RevealedCostCreature { power, .. } => (power, zone == Zone::Hand),
            _ => return 0,
        };
        if !still_expected || self.object_ref(event.object.card) != event.object {
            return saved;
        }
        let view = self.object_view(event.object.card);
        if view.is_creature() { view.power } else { 0 }
    }
    pub(super) fn event_object_guard(&self, p: &SpellView) -> bool {
        let StackKind::TriggeredAbility { ability } = p.kind else {
            return true;
        };
        let condition = p.trigger_definition().triggers()[usize::from(ability)]
            .condition
            .event();
        if condition == TriggerCondition::NontokenCreatureEntersYouWithoutSameName {
            let Some(event) = p.event_object.as_deref() else {
                return false;
            };
            let EventObjectFacts::BattlefieldName(last_name) = event.facts else {
                return false;
            };
            let subject = event.object;
            let name =
                if self.on_battlefield(subject.card) && self.object_ref(subject.card) == subject {
                    self.object_name(subject.card)
                } else {
                    last_name
                };
            return self.no_other_creature_shares_entrant_name(p.controller, subject, name);
        }
        if !matches!(
            condition,
            TriggerCondition::OtherCreatureEntersYouIfGreaterStats
                | TriggerCondition::OtherControlledCreatureEntersOrDiesIfGreaterPower
        ) {
            return true;
        }
        let Some(e) = p.event_object.as_ref() else {
            return false;
        };
        let EventObjectFacts::CreatureComparison(entrant) = e.facts else {
            unreachable!("comparison facts");
        };
        let source = match p
            .source_quantity_lki
            .as_ref()
            .and_then(|q| q.creature_comparison)
        {
            Some(value) => value,
            None => return false,
        };
        let Some(identity) = p.source else {
            return false;
        };
        let subject = self.comparison_facts(e.object, entrant);
        let source = self.comparison_facts(identity.object, source);
        if condition == TriggerCondition::OtherControlledCreatureEntersOrDiesIfGreaterPower {
            subject.has_greater_power_than(source)
        } else {
            subject.greater_than(source)
        }
    }
    pub(super) fn attached_tap_triggers(&mut self, changed: &[(Player, CardId)]) {
        if changed.is_empty() || self.state.tap_sources.is_empty() {
            return;
        }
        let sources = self.state.tap_sources.clone();
        for id in sources {
            if !self.has_trigger(id, |a| {
                matches!(
                    a.condition.event(),
                    TriggerCondition::AttachedCreatureBecomesTapped
                        | TriggerCondition::AttachedPermanentBecomesTapped
                )
            }) {
                continue;
            }
            let Some(recipient) = self.attachment_recipient(id) else {
                continue;
            };
            if !changed.iter().any(|&(_, id)| id == recipient.card) {
                continue;
            }
            let source = self.object_view(id);
            for (index, ability) in source.trigger_templates() {
                let matches = match ability.condition.event() {
                    TriggerCondition::AttachedCreatureBecomesTapped => {
                        self.is_creature(recipient.card)
                    }
                    TriggerCondition::AttachedPermanentBecomesTapped => true,
                    _ => false,
                };
                if matches && self.queue_trigger(&source, index) {
                    let facts = EventObjectFacts::DamageActor(self.damage_source(recipient.card));
                    self.state
                        .pending_trigger_mut()
                        .set_event_object(EventObjectView {
                            object: recipient,
                            facts,
                            semantic_objects: None,
                            conniver_creature: None,
                            subtype_lki: None,
                        });
                }
            }
        }
    }
    pub(super) fn bind_trigger_damage_actor(&mut self, object: ObjectRef) {
        let damage = self.damage_source(object.card);
        self.state
            .pending_trigger_mut()
            .set_event_object(EventObjectView {
                object,
                facts: EventObjectFacts::DamageActor(damage),
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            });
    }

    fn bearer_and_types(&self, item: &SpellView) -> Option<(ObjectRef, subtypes::CreatureTypeSet)> {
        use ability_world::CharacteristicWorld;
        let event = item.event_object.as_ref()?;
        let EventObjectFacts::DamageActor(saved) = event.facts else {
            return None;
        };
        let query = self.characteristic_query();
        let bearer = event.object;
        // CR 608.2h supplies the bearer’s last known
        // types if this exact object left before the ability resolved.
        let types = if self.on_battlefield(bearer.card) && self.object_ref(bearer.card) == bearer {
            query
                .subtypes(bearer.card)
                .creature_type_set(query.definition(bearer.card))
        } else {
            saved
                .facts
                .granted_subtypes
                .creature_type_set(saved.facts.card)
        };
        Some((bearer, types))
    }

    pub(super) fn boost_bearer_and_shared_types(
        &mut self,
        item: &SpellView,
        bonus: crate::cards::EquipmentSpec,
    ) {
        use ability_world::CharacteristicWorld;
        let Some((bearer, types)) = self.bearer_and_types(item) else {
            return;
        };
        let query = self.characteristic_query();
        // Freeze the recipients before applying either the modifiers or the
        // keywords. There is no controller restriction or targeting.
        let recipients: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                if object.zone != Zone::Battlefield {
                    return None;
                }
                let id = index as CardId;
                (self.object_ref(id) == bearer
                    || (!types.is_empty()
                        && query.kinds(id) & 1 != 0
                        && types.intersects(
                            query.subtypes(id).creature_type_set(query.definition(id)),
                        )))
                .then_some(id)
            })
            .collect();
        for &id in &recipients {
            self.state.objects[id as usize].growth += bonus.stats;
        }
        if bonus.keywords != Keywords::NONE {
            self.grant_keyword_effects(
                &recipients,
                item.source.or_rollback("sacrificed attachment").object,
                bonus.keywords,
            );
        }
    }

    pub(super) fn put_counters_on_attack_bearer_and_shared_creature_types(
        &mut self,
        item: &SpellView,
        kind: CounterKind,
        amount: u64,
    ) {
        let Some((bearer, types)) = self.bearer_and_types(item) else {
            return;
        };
        self.put_shared_type_counters(
            item.controller,
            types,
            bearer,
            true,
            Counters::of(kind, amount),
        );
    }

    pub(super) fn put_counters_on_other_creatures_sharing_exiled_type(
        &mut self,
        item: &SpellView,
        kind: CounterKind,
        amount: u64,
    ) {
        use ability_world::CharacteristicWorld;
        let (Some(event), Some(source)) = (item.event_object.as_deref(), item.source) else {
            return;
        };
        let Some(saved) = event.subtype_lki else {
            return;
        };
        let id = event.object.card;
        let types = if self.object_ref(id) == event.object
            && self.state.objects[id as usize].zone == Zone::Exile
        {
            let query = self.characteristic_query();
            query.subtypes(id).creature_type_set(query.definition(id))
        } else {
            saved.granted_subtypes.creature_type_set(saved.card)
        };
        self.put_shared_type_counters(
            item.controller,
            types,
            source.object,
            false,
            Counters::of(kind, amount),
        );
    }

    fn put_shared_type_counters(
        &mut self,
        controller: Player,
        types: subtypes::CreatureTypeSet,
        exception: ObjectRef,
        include_exception: bool,
        counters: Counters,
    ) {
        use ability_world::CharacteristicWorld;
        let query = self.characteristic_query();
        let changes = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, permanent)| {
                if permanent.zone != Zone::Battlefield {
                    return None;
                }
                let id = id as CardId;
                let recipient = self.object_ref(id);
                let receives = if recipient == exception {
                    include_exception
                } else {
                    !types.is_empty()
                        && permanent.controller == controller
                        && query.kinds(id) & 1 != 0
                        && types
                            .intersects(query.subtypes(id).creature_type_set(query.definition(id)))
                };
                receives.then(|| (recipient, counters.clone()))
            })
            .collect();
        self.effect_counters(changes, replacements::ResumeMode::Program);
    }

    pub(super) fn attached_creature_power_damage(
        &mut self,
        item: &SpellView,
        players: Option<PlayerSet>,
    ) {
        let Some(aura) = item.source else {
            return;
        };
        let attached = if self.on_battlefield(aura.id) && self.object_ref(aura.id) == aura.object {
            self.state.objects[aura.id as usize].attached_to
        } else {
            item.source_attachment
        };
        let Some(attached) = attached else {
            return;
        };
        let source =
            if self.on_battlefield(attached.card) && self.object_ref(attached.card) == attached {
                Some(self.damage_source(attached.card))
            } else if item
                .event_object
                .as_ref()
                .is_some_and(|event| event.object == attached)
            {
                self.event_object_damage_source(item)
            } else {
                None
            };
        if let Some(source) = source {
            if let Some(players) = players {
                self.damage_players_by_actor_power(item, players, source);
            } else {
                self.damage_targets_by_actor_power(item, source);
            }
        }
    }

    fn event_object_damage_source(&self, item: &SpellView) -> Option<DamageSource> {
        let event = item.event_object.as_deref()?;
        let EventObjectFacts::DamageActor(saved) = event.facts else {
            return None;
        };
        Some(
            if (self.on_battlefield(event.object.card)
                || self.state.objects[event.object.card as usize].zone == Zone::Stack)
                && self.object_ref(event.object.card) == event.object
            {
                self.damage_source(event.object.card)
            } else {
                saved
            },
        )
    }

    pub(super) fn event_object_power_damage(&mut self, item: &SpellView) {
        if let Some(source) = self.event_object_damage_source(item) {
            self.damage_targets_by_actor_power(item, source);
        }
    }

    pub(super) fn event_object_damage_targets(&mut self, item: &SpellView, amount: i128) {
        if let Some(source) = self.event_object_damage_source(item) {
            self.damage_targets_by_actor(item, source, amount);
        }
    }

    fn damage_targets_by_actor_power(&mut self, item: &SpellView, source: DamageSource) {
        // CR208.3: a current noncreature permanent has no power; do not read
        // printed Vehicle stats or reuse its previous creature characteristics.
        let amount = if source.facts.kinds & 1 != 0 {
            source.facts.power.max(0)
        } else {
            0
        };
        self.damage_targets_by_actor(item, source, amount);
    }

    fn damage_targets_by_actor(&mut self, item: &SpellView, source: DamageSource, amount: i128) {
        let events = item
            .targets
            .iter()
            .filter(|b| self.same_target_object(**b))
            .map(|b| DamageEvent {
                source,
                target: b.target,
                amount,
                combat: false,
                preventable: true,
            })
            .collect::<Vec<_>>();
        self.apply_damage_batch(&events);
    }
    pub(super) fn event_object_power_damage_players(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
    ) {
        let Some(source) = self.event_object_damage_source(item) else {
            return;
        };
        self.damage_players_by_actor_power(item, players, source);
    }

    fn damage_players_by_actor_power(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        source: DamageSource,
    ) {
        let amount = if source.facts.is_creature() {
            source.facts.power.max(0)
        } else {
            0
        };
        let events = self
            .program_players(players, item)
            .map(|player| DamageEvent {
                source,
                target: Target::Player(player),
                amount,
                combat: false,
                preventable: true,
            })
            .collect::<Vec<_>>();
        self.apply_damage_batch(&events);
    }
    pub(super) fn event_object_damage_players(
        &mut self,
        p: &SpellView,
        players: PlayerSet,
        amount: i128,
    ) {
        let source = self
            .event_object_damage_source(p)
            .or_rollback("independent event damage actor");
        let events: Vec<_> = self
            .program_players(players, p)
            .map(|player| DamageEvent {
                source,
                target: Target::Player(player),
                amount,
                combat: false,
                preventable: true,
            })
            .collect();
        self.apply_damage_batch(&events);
    }
    pub(super) fn event_object_controller(&self, item: &SpellView) -> Option<Player> {
        let event = item.event_object.as_ref()?;
        let saved = match event.facts {
            EventObjectFacts::Controller(controller) => controller,
            EventObjectFacts::DamageActor(source) => source.controller,
            EventObjectFacts::DamageActorAtEvent(source) => return Some(source.controller),
            _ => return None,
        };
        self.current_or_phased_controller(event.object)
            .or(Some(saved))
    }

    pub(super) fn current_or_phased_controller(&self, reference: ObjectRef) -> Option<Player> {
        let object = self.state.objects.get(reference.card as usize)?;
        if object.generation != reference.generation {
            return None;
        }
        match object.zone {
            Zone::Battlefield | Zone::Stack => Some(object.controller),
            Zone::PhasedOut => object.phased_out_under,
            _ => None,
        }
    }
    /// A surviving attacker uses its current combat assignment; an attacker
    /// that left the battlefield uses its last assignment. The damage dealer
    /// remains the source of this ability.
    pub(super) fn damage_attacked_player_or_planeswalker(
        &mut self,
        item: &SpellView,
        amount: i128,
    ) {
        let event = item
            .event_object
            .as_ref()
            .filter(|event| matches!(event.facts, EventObjectFacts::DefenderAttackDepartures(_)));
        let source = event.map_or_else(
            || item.source.or_rollback("attack damage source").object,
            |event| event.object,
        );
        let defender = if self.has_not_left_battlefield(source) {
            if !self.on_battlefield(source.card) || !self.is_creature(source.card) {
                return;
            }
            self.state
                .attackers
                .iter()
                .find(|attack| attack.card == source.card)
                .and_then(|attack| attack.defender)
        } else if let Some(event) = event
            && let EventObjectFacts::DefenderAttackDepartures(saved) = &event.facts
        {
            saved
                .iter()
                .find_map(|&(attacker, defender, _)| (attacker == source).then_some(defender))
        } else {
            None
        };
        let target = match defender {
            Some(CombatDefender::Player(player)) => Target::Player(player),
            Some(CombatDefender::Planeswalker(walker))
                if self.on_battlefield(walker.card)
                    && self.object_ref(walker.card) == walker
                    && self.current_kinds(walker.card) & crate::cards::PLANESWALKER_KIND != 0 =>
            {
                Target::Card(walker.card)
            }
            _ => return,
        };
        self.apply_damage_batch(&[DamageEvent {
            source: self.program_damage_source(item),
            target,
            amount,
            combat: false,
            preventable: true,
        }]);
    }

    pub(super) fn damage_to_event_object(
        &mut self,
        item: &SpellView,
        amount: i128,
        remember_subtype: Option<&'static str>,
    ) {
        let remembering = remember_subtype.map(|subtype| {
            let receipt = programs::RememberedDamage {
                permanents: Some(Default::default()),
                permanent_subtype: Some(subtype),
                ..Default::default()
            };
            self.state
                .active_resolution_mut()
                .facts
                .get_or_insert_with(Default::default)
                .damage = Some(receipt);
            item.id
        });
        let Some(event) = item.event_object.as_ref() else {
            return;
        };
        let object = event.object;
        if self.object_ref(object.card) == object && self.can_receive_damage(object.card) {
            self.apply_damage_batch_recording(
                &[DamageEvent {
                    source: self.program_damage_source(item),
                    target: Target::Card(object.card),
                    amount,
                    combat: false,
                    preventable: true,
                }],
                remembering,
            );
        }
    }

    pub(super) fn damage_event_object_controller(&mut self, item: &SpellView, amount: i32) {
        let controller = self
            .event_object_controller(item)
            .or_rollback("blocker controller facts");
        self.apply_damage_batch(&[DamageEvent {
            source: self.program_damage_source(item),
            target: Target::Player(controller),
            amount: i128::from(amount),
            combat: false,
            preventable: true,
        }]);
    }
}
