//! Target acquisition is an actual event; queries and provisional edits stay pure.
use super::{ability_world::CharacteristicWorld, *};
use crate::cards::{CREATURE_KIND, CreatureType, INSTANT_OR_SORCERY};
use std::{cell::OnceCell, collections::BTreeMap};

#[path = "engine_target_ward.rs"]
mod ward;

#[cfg(feature = "test-support")]
thread_local! {
    static ACTIVATION_TARGET_SOURCE_VIEWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct PreviousTargetAcquisitions {
    pub(super) binding: bool,
    pub(super) object: bool,
    pub(super) controller: bool,
}

#[derive(Default)]
pub(super) struct TargetObserverIndex {
    attached: linear::IdMap<Vec<CardId>>,
    grants: Option<Box<TargetGrantIndex>>,
    ward: Option<Box<ward::WardIndex>>,
    controlled: [ControllerObservers; 2],
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ObserverEvent {
    CreatureBySpell,
    OpposingCreatureByControlledItem,
    OpposingCreature,
    OpposingCreatureOrSpell,
    OpposingPermanent,
    OpposingPlayer,
    FirstOpposingPlayerOrPermanent,
    OpposingPlayerOrOtherPermanent,
}

#[derive(Clone, Copy)]
struct Observer {
    source_order: usize,
    source: CardId,
    slot: usize,
    condition: TriggerCondition,
}

#[derive(Default)]
struct ControllerObservers {
    events: BTreeMap<ObserverEvent, Vec<Observer>>,
    counters: BTreeMap<CounterKind, Vec<Observer>>,
    creature_types: BTreeMap<usize, Vec<Observer>>,
    instant_sorcery_types: BTreeMap<usize, Vec<Observer>>,
    other_subtypes: BTreeMap<&'static str, Vec<Observer>>,
    opposing_item_subtypes: BTreeMap<&'static str, Vec<Observer>>,
    opposing_creature_subtypes: BTreeMap<&'static str, Vec<Observer>>,
    controlled_abilities: Vec<Observer>,
    named_land_abilities: BTreeMap<&'static str, Vec<Observer>>,
}

struct TargetObservation {
    target: Target,
    kind: StackKind,
    opponent: bool,
    creature: bool,
    instant_sorcery: bool,
    first_for_controller: bool,
}

impl ControllerObservers {
    fn record(&mut self, observer: Observer) {
        use ObserverEvent::*;
        let event = match observer.condition {
            TriggerCondition::ControlledTypeTargetedByInstantSorcery(types) => {
                for kind in types {
                    self.instant_sorcery_types
                        .entry(kind.index())
                        .or_default()
                        .push(observer);
                }
                return;
            }
            TriggerCondition::ControlledCreatureSubtypeTargeted(subtype) => {
                if let Some(creature_type) = CreatureType::from_name(subtype) {
                    self.creature_types
                        .entry(creature_type.index())
                        .or_default()
                        .push(observer);
                } else {
                    self.other_subtypes
                        .entry(subtype)
                        .or_default()
                        .push(observer);
                }
                return;
            }
            TriggerCondition::OpponentTargetsControlledPermanentOfSubtype(subtype) => {
                self.opposing_item_subtypes
                    .entry(subtype)
                    .or_default()
                    .push(observer);
                return;
            }
            TriggerCondition::OpponentTargetsControlledCreatureOfSubtype(subtype) => {
                self.opposing_creature_subtypes
                    .entry(subtype)
                    .or_default()
                    .push(observer);
                return;
            }
            TriggerCondition::OpponentSpellTargetsControlledCreatureWithCounter(kind) => {
                self.counters.entry(kind).or_default().push(observer);
                return;
            }
            TriggerCondition::ControlledAbilityTargetsPlayerOrPermanent => {
                self.controlled_abilities.push(observer);
                return;
            }
            TriggerCondition::OtherCreatureTargetedByControlledLandAbility { name } => {
                self.named_land_abilities
                    .entry(name)
                    .or_default()
                    .push(observer);
                return;
            }
            TriggerCondition::ControlledCreatureTargetedBySpell => CreatureBySpell,
            TriggerCondition::ControlledSpellOrAbilityTargetsOpposingCreature => {
                OpposingCreatureByControlledItem
            }
            TriggerCondition::OpponentTargetsControlledCreature => OpposingCreature,
            TriggerCondition::OpponentTargetsControlledCreatureOrSpell => OpposingCreatureOrSpell,
            TriggerCondition::OpponentTargetsControlledPermanent => OpposingPermanent,
            TriggerCondition::OpponentTargetsController => OpposingPlayer,
            TriggerCondition::OpponentTargetsControllerOrPermanents => {
                FirstOpposingPlayerOrPermanent
            }
            TriggerCondition::OpponentTargetsControllerOrOtherPermanent => {
                OpposingPlayerOrOtherPermanent
            }
            _ => return,
        };
        self.events.entry(event).or_default().push(observer);
    }

    fn qualifying(&self, game: &Game, observation: TargetObservation) -> Vec<Observer> {
        use ObserverEvent::*;
        let TargetObservation {
            target,
            kind,
            opponent,
            creature,
            instant_sorcery,
            first_for_controller,
        } = observation;
        let permanent = matches!(target, Target::Card(_));
        let player = matches!(target, Target::Player(_));
        let inherent = matches!(kind, StackKind::InherentRule { .. });
        let spell = kind == StackKind::Spell;
        let mut found = Vec::new();
        for (key, uses_key) in [
            (CreatureBySpell, creature && permanent && spell),
            (
                OpposingCreatureByControlledItem,
                opponent && creature && permanent && !inherent,
            ),
            (OpposingCreature, opponent && creature && permanent),
            (OpposingCreatureOrSpell, opponent && creature),
            (OpposingPermanent, opponent && permanent),
            (OpposingPlayer, opponent && player && !inherent),
            (
                FirstOpposingPlayerOrPermanent,
                opponent && (player || permanent) && first_for_controller,
            ),
            (
                OpposingPlayerOrOtherPermanent,
                opponent && (player || permanent),
            ),
        ] {
            if uses_key && let Some(rows) = self.events.get(&key) {
                append_observers(&mut found, rows);
            }
        }
        let match_spell_types = instant_sorcery && !self.instant_sorcery_types.is_empty();
        if let Target::Card(id) = target {
            let match_creature = creature && !inherent;
            let match_creature_types = match_creature && !self.creature_types.is_empty();
            let match_other = match_creature && !self.other_subtypes.is_empty();
            let match_opposing = opponent && !inherent && !self.opposing_item_subtypes.is_empty();
            let match_opposing_creature =
                opponent && match_creature && !self.opposing_creature_subtypes.is_empty();
            if match_creature_types
                || match_spell_types
                || match_other
                || match_opposing
                || match_opposing_creature
            {
                let subtypes = game.granted_subtypes(id);
                let card = game.state.objects[id as usize].card;
                if match_creature_types || match_spell_types {
                    for creature_type in subtypes.creature_type_set(card).indices() {
                        legality_work::charge(1);
                        if match_creature_types
                            && let Some(rows) = self.creature_types.get(&creature_type)
                        {
                            append_observers(&mut found, rows);
                        }
                        if match_spell_types
                            && let Some(rows) = self.instant_sorcery_types.get(&creature_type)
                        {
                            append_observers(&mut found, rows);
                        }
                    }
                }
                // Preserve typed observers using the live noncreature subtype
                // of a creature land, creature artifact, or similar object.
                for (applies, bucket) in [
                    (match_other, &self.other_subtypes),
                    (match_opposing, &self.opposing_item_subtypes),
                    (match_opposing_creature, &self.opposing_creature_subtypes),
                ] {
                    if !applies {
                        continue;
                    }
                    legality_work::charge(bucket.len());
                    for (&subtype, rows) in bucket {
                        if subtypes.has(card, subtype) {
                            append_observers(&mut found, rows);
                        }
                    }
                }
            }
            if creature && opponent && spell && !self.counters.is_empty() {
                let counters = game.counter_amounts(id);
                let hot = [
                    CounterKind::PlusOne,
                    CounterKind::MinusOne,
                    CounterKind::Stun,
                    CounterKind::Loyalty,
                    CounterKind::Lore,
                ];
                let named = counters.named.into_iter().flat_map(|counts| {
                    let entries = legality_work::rows(counts.entries());
                    entries.iter().map(|&(kind, _)| kind)
                });
                for kind in hot
                    .into_iter()
                    .filter(|&kind| counters.get(kind) > 0)
                    .chain(named)
                {
                    legality_work::charge(1);
                    if let Some(rows) = self.counters.get(&kind) {
                        append_observers(&mut found, rows);
                    }
                }
            }
        }
        // An observer can occur in multiple subtype buckets. Merge in original
        // registry order, then template order within each exact source.
        linear::order(&mut found, |row| {
            ((row.source_order as u128) << 64) | row.slot as u128
        });
        if match_spell_types {
            // A Changeling can satisfy several clauses of one trigger. Other
            // trigger slots and separate providers must remain independent.
            found.dedup_by_key(|row| (row.source_order, row.slot));
        }
        found
    }
}

fn append_observers(found: &mut Vec<Observer>, rows: &[Observer]) {
    legality_work::relation_reads(rows.len());
    found.extend_from_slice(legality_work::rows(rows));
}

#[derive(Default)]
struct TargetGrantIndex {
    // All rows belong to the same immutable acquisition cohort. A provider
    // can itself be enchanted, so use a single view for either role.
    views: linear::IdMap<Option<ObjectView>>,
    live: linear::IdSet,
    instances: linear::IdMap<Vec<(AttachmentTriggerView, Option<usize>)>>,
    creature_targets: linear::IdMap<Vec<(AttachmentTriggerView, usize)>>,
    providers: copy_grant_origins::BatchProviders,
}

impl TargetGrantIndex {
    fn instance_key(provider: CardId, slot: u16) -> u128 {
        (u128::from(provider) << 16) | u128::from(slot)
    }

    /// The same provider may grant a trigger to several recipients in a
    /// single acquisition. Identity includes the exact surviving layer slot.
    fn freeze_creature_targets(
        &mut self,
        game: &Game,
        query: &characteristic_query::CharacteristicQuery<'_>,
        origins: &copy_grant_origins::BatchOrigins,
        recipient: ObjectRef,
    ) {
        let Some(grants) = query.visible_ability_grants(recipient.card) else {
            return;
        };
        for (slot, row) in grants.enumerate() {
            legality_work::charge(1);
            let (
                ability_order::GrantedAbilityKind::TriggeredTemplate(ability),
                Some((line, fragment)),
            ) = (row.kind, row.fragment)
            else {
                continue;
            };
            if !row.granting_card.static_ability_groups().iter().any(|group| {
                group.line == line && matches!(
                    group.fragments.get(usize::from(fragment)),
                    Some(crate::cards::StaticAbilityFragment::OpposingCreatureTargetTrigger {ability: template}) if *template == ability
                )
            }) {
                continue;
            }
            let event = Self::static_event(game, origins, recipient, row, line, fragment, ability);
            self.creature_targets
                .entry(linear::identity(Some(recipient)))
                .push((event, slot));
        }
    }

    fn static_event(
        game: &Game,
        origins: &copy_grant_origins::BatchOrigins,
        recipient: ObjectRef,
        row: &ability_order::GrantedAbilityKey,
        line: u16,
        fragment: u16,
        ability: u16,
    ) -> AttachmentTriggerView {
        let provider = row.source;
        let origin = origins.get(game, provider);
        AttachmentTriggerView {
            grantor: provider,
            granting_card: row.granting_card,
            recipient,
            defender: None,
            granted: true,
            origin,
            static_origin: Some(StaticTriggerOrigin {
                provider,
                line,
                fragment,
                ability,
                timestamp: origin.unwrap_or(row.timestamp),
            }),
        }
    }

    fn freeze(
        &mut self,
        game: &Game,
        query: &characteristic_query::CharacteristicQuery<'_>,
        sources: &[CardId],
    ) {
        let mut recipients = linear::IdSet::default();
        let origins = copy_grant_origins::BatchOrigins::default();
        for &id in legality_work::rows(sources) {
            let giver = self.views.entry(u128::from(id)).get_or_insert_with(|| {
                query.object_view_with_provided_origin(id, origins.get(game, game.object_ref(id)))
            });
            let Some(recipient) = giver.attached_to else {
                continue;
            };
            if !game.live_attachment_grants_trigger(query, giver, recipient) {
                continue;
            }
            self.live.insert(id);
            let layered = giver.abilities.is_some();
            let grant = AttachmentTriggerView {
                grantor: giver.reference,
                granting_card: giver.card,
                recipient,
                defender: None,
                static_origin: None,
                granted: true,
                origin: giver.copied_grant_origin(),
            };
            let first = recipients.insert(linear::identity(Some(recipient)));
            if first {
                self.views
                    .entry(u128::from(recipient.card))
                    .get_or_insert_with(|| {
                        query.object_view_with_provided_origin(
                            recipient.card,
                            origins.get(game, recipient),
                        )
                    });
            }
            if !first && layered {
                continue;
            }
            // Without an evaluated ability layer, the printed fragments are
            // authoritative. Visit them once, even if several share a slot.
            let Some(grants) = query.visible_ability_grants(recipient.card) else {
                for instance in query.indexed_static_triggers(grant, None) {
                    let origin = instance.static_origin.or_rollback("static grant identity");
                    self.instances
                        .entry(Self::instance_key(id, origin.ability))
                        .push((instance, None));
                }
                continue;
            };
            // Enumerate the surviving rows once per host. The slot is the
            // exact position in this host's frozen AbilityAvailabilityView.
            for (slot, row) in grants.enumerate() {
                let (
                    ability_order::GrantedAbilityKind::TriggeredTemplate(ability),
                    Some((line, fragment)),
                ) = (row.kind, row.fragment)
                else {
                    continue;
                };
                let provider = row.source;
                if !game.on_battlefield(provider.card)
                    || game.object_ref(provider.card) != provider
                    || game.state.objects[provider.card as usize].attached_to != Some(recipient)
                {
                    continue;
                }
                let event =
                    Self::static_event(game, &origins, recipient, row, line, fragment, ability);
                self.instances
                    .entry(Self::instance_key(provider.card, ability))
                    .push((event, Some(slot)));
            }
        }
    }
}

impl TargetObserverIndex {
    pub(super) fn queue_creature_target_grants(
        &self,
        game: &mut Game,
        source: &ObjectView,
        item: &SpellView,
    ) {
        let Some(grants) = &self.grants else { return };
        let Some(instances) = grants
            .creature_targets
            .get(linear::identity(Some(source.reference)))
        else {
            return;
        };
        legality_work::relation_reads(instances.len());
        for &(event, slot) in legality_work::rows(instances) {
            let index = usize::from(
                event
                    .static_origin
                    .or_rollback("granted target ability")
                    .ability,
            );
            let trigger = &event.granting_card.triggers()[index];
            game.queue_self_targeted(
                source,
                index,
                trigger,
                Some((event, Some(slot), &grants.providers)),
                item,
            );
        }
    }

    pub(super) fn finish(&self, game: &mut Game) {
        if let Some(grants) = &self.grants {
            grants.providers.finish(game);
        }
    }

    pub(super) fn target_view(&self, recipient: ObjectRef) -> Option<&ObjectView> {
        self.grants
            .as_ref()?
            .views
            .get(u128::from(recipient.card))?
            .as_ref()
            .filter(|view| view.reference == recipient)
    }

    fn build(game: &Game) -> Self {
        ability_evaluation::during_visit(game, || Self::collect(game, &[]))
    }

    fn collect(game: &Game, ward_givers: &[CardId]) -> Self {
        let mut index = Self::default();
        let mut grantors = Vec::new();
        let sources = game
            .state
            .ability_target_sources
            .as_ref()
            .map_or(&[][..], |rows| rows.as_slice());
        legality_work::relation_reads(sources.len());
        let world = game.characteristic_query();
        for (source_order, &id) in sources.iter().enumerate() {
            if !game.on_battlefield(id) || !world.printed_abilities_available(id) {
                continue;
            }
            let object = &game.state.objects[id as usize];
            let acquired =
                borrowed_activations::chosen_trigger_donor(game, id).map(|grant| grant.definition);
            let copied = copied_triggers::templates(game, id);
            let mut observes_attachment = false;
            let mut grants_target = false;
            for (slot, ability) in
                granted_abilities::trigger_templates(object.card, acquired, copied)
            {
                legality_work::charge(1);
                let condition = ability.condition.event();
                grants_target |= ability.condition.is_granted()
                    && matches!(condition, TriggerCondition::SelfTargeted { .. });
                observes_attachment |= matches!(
                    condition,
                    TriggerCondition::AttachedCreatureTargeted { .. }
                        | TriggerCondition::SelfEntersOrTargetedByAuraSpell {
                            enchanted_creature: true
                        }
                );
                // These buckets are keyed by the controller of the target.
                let recipient_controller = if condition
                    == TriggerCondition::ControlledSpellOrAbilityTargetsOpposingCreature
                {
                    object.controller.other()
                } else {
                    object.controller
                };
                index.controlled[recipient_controller.index()].record(Observer {
                    source_order,
                    source: id,
                    slot,
                    condition,
                });
            }
            if (observes_attachment || grants_target)
                && let Some(recipient) = object.attached_to
            {
                if grants_target {
                    grantors.push(id);
                }
                index
                    .attached
                    .entry(linear::identity(Some(recipient)))
                    .push(id);
            }
        }
        if !ward_givers.is_empty() {
            let mut seen = linear::IdSet::cards(&grantors);
            grantors.extend(ward_givers.iter().copied().filter(|&id| seen.insert(id)));
        }
        if !grantors.is_empty() {
            let mut grants = Box::<TargetGrantIndex>::default();
            grants.freeze(game, &world.with_contributor_index(), &grantors);
            index.grants = Some(grants);
        }
        index
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type Sources = Option<SharedVec<CardId>>;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(sources: &Sources) -> usize {
    sources.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<CardId>>() + rows.len() * std::mem::size_of::<CardId>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn crime_target(&self, player: Player, bound: BoundTarget) -> bool {
        match bound.target {
            Target::Player(target) => target != player,
            Target::Card(id) => bound.object.is_some_and(|reference| {
                self.state.objects.get(id as usize).is_some_and(|object| {
                    self.object_ref(id) == reference
                        && match object.zone {
                            Zone::Battlefield => object.controller != player,
                            Zone::Graveyard => object.is_card() && object.owner != player,
                            _ => false,
                        }
                })
            }),
            Target::Spell(_) | Target::Stack(_) => self
                .bound_stack_item(&bound)
                .is_some_and(|target| target.controller != player),
        }
    }

    pub(super) fn record_committed_crime(&mut self, item: &SpellView) {
        let committed = !item.is_copy
            && match item.kind {
                StackKind::Spell => item.cast.is_some(),
                StackKind::ActivatedAbility { .. } | StackKind::TriggeredAbility { .. } => true,
                _ => false,
            };
        if !committed
            || (self.state.players[item.controller.index()].committed_crime_this_turn
                && self.state.ability_target_sources.is_none())
            || !item
                .targets
                .iter()
                .any(|&target| self.crime_target(item.controller, target))
        {
            return;
        }
        self.state.players[item.controller.index()].committed_crime_this_turn = true;
        let sources: Vec<_> = self
            .state
            .ability_target_sources
            .iter()
            .flat_map(|sources| sources.iter().copied())
            .filter(|&id| {
                let object = &self.state.objects[id as usize];
                object.controller == item.controller
                    && self.has_trigger(id, |a| {
                        a.condition.event() == TriggerCondition::CommittedCrime
                    })
            })
            .collect();
        for id in sources {
            let source = self.object_view(id);
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::CommittedCrime {
                    self.queue_trigger(&source, index);
                }
            }
        }
    }
    pub(super) fn register_ability_target_source(&mut self, id: CardId) {
        let zone = self.state.objects[id as usize].zone;
        if self.has_trigger(id, |a| {
            let event = a.condition.event();
            match zone {
                Zone::Battlefield => {
                    a.condition.origin() != Some(TargetZone::Graveyard)
                        && (a.condition.is_granted()
                            && matches!(event, TriggerCondition::SelfTargeted { .. })
                            || matches!(
                        event,
                        TriggerCondition::CommittedCrime
                            | TriggerCondition::ControlledAbilityTargetsPlayerOrPermanent
                            | TriggerCondition::OtherCreatureTargetedByControlledLandAbility { .. }
                            | TriggerCondition::SelfEntersOrTargetedByAuraSpell {
                                enchanted_creature: true
                            }
                            | TriggerCondition::ControlledCreatureTargetedByBackup
                            | TriggerCondition::ControlledCreatureTargetedBySpell
                            | TriggerCondition::ControlledSpellOrAbilityTargetsOpposingCreature
                            | TriggerCondition::ControlledCreatureSubtypeTargeted(_)
                            | TriggerCondition::ControlledTypeTargetedByInstantSorcery(_)
                            | TriggerCondition::AttachedCreatureTargeted { .. }
                            | TriggerCondition::OpponentTargetsControlledCreatureOrSpell
                            | TriggerCondition::OpponentTargetsControlledCreature
                            | TriggerCondition::OpponentSpellTargetsControlledCreatureWithCounter(
                                _
                            )
                            | TriggerCondition::OpponentTargetsController
                            | TriggerCondition::OpponentTargetsControllerOrPermanents
                            | TriggerCondition::OpponentTargetsControlledPermanent
                            | TriggerCondition::OpponentTargetsControlledPermanentOfSubtype(_)
                            | TriggerCondition::OpponentTargetsControlledCreatureOfSubtype(_)
                            | TriggerCondition::OpponentTargetsControllerOrOtherPermanent
                    ))
                }
                Zone::Graveyard => {
                    a.condition.origin() == Some(TargetZone::Graveyard)
                        && event == TriggerCondition::CommittedCrime
                }
                _ => false,
            }
        }) {
            let sources = self.state.ability_target_sources.get_or_insert_default();
            if !sources.contains(&id) {
                sources.push(id);
            }
        }
    }
    pub(super) fn forget_ability_target_source(&mut self, id: CardId) {
        if let Some(sources) = &mut self.state.ability_target_sources {
            sources.retain(|&source| source != id);
            if sources.is_empty() {
                self.state.ability_target_sources = None;
            }
        }
    }
    pub(super) fn enchanted_creature_targeted(
        &mut self,
        item: &SpellView,
        target: ObjectRef,
        aura_spell: bool,
        observers: &OnceCell<TargetObserverIndex>,
    ) {
        if self.state.ability_target_sources.is_none() || self.state.attachment_sources.is_empty() {
            return;
        }
        let observers = observers.get_or_init(|| TargetObserverIndex::build(self));
        let Some(ids) = observers.attached.get(linear::identity(Some(target))) else {
            return;
        };
        let bearer = observers.target_view(target);
        if !bearer.map_or_else(|| self.is_creature(target.card), ObjectView::is_creature) {
            return;
        }
        legality_work::relation_reads(ids.len());
        for &id in legality_work::rows(ids) {
            let direct;
            let source = if let Some(view) = observers.target_view(self.object_ref(id)) {
                view
            } else {
                direct = self.object_view(id);
                &direct
            };
            for (index, ability) in source.trigger_templates() {
                if ability.condition.is_granted()
                    && matches!(
                        ability.condition.event(),
                        TriggerCondition::SelfTargeted { .. }
                    )
                    && let (Some(bearer), Some(grants), Ok(slot)) =
                        (bearer, &observers.grants, u16::try_from(index))
                    && grants.live.contains(id)
                    && let Some(instances) = grants
                        .instances
                        .get(TargetGrantIndex::instance_key(id, slot))
                {
                    for &(grant, position) in legality_work::rows(instances) {
                        self.queue_self_targeted(
                            bearer,
                            index,
                            ability,
                            Some((grant, position, &grants.providers)),
                            item,
                        );
                    }
                } else if let TriggerCondition::AttachedCreatureTargeted { spells_only } =
                    ability.condition.event()
                {
                    if (!spells_only || item.kind == StackKind::Spell)
                        && !matches!(item.kind, StackKind::InherentRule { .. })
                        && self.queue_trigger(source, index)
                    {
                        self.bind_trigger_damage_actor(target);
                    }
                } else if aura_spell
                    && matches!(
                        ability.condition.event(),
                        TriggerCondition::SelfEntersOrTargetedByAuraSpell {
                            enchanted_creature: true
                        }
                    )
                    && self.queue_trigger(source, index)
                {
                    let packet = self.state.pending_trigger_mut();
                    packet.refer_objects(Some(target));
                    packet.refer_sources(item.semantic_stack_reference());
                }
            }
        }
    }

    #[cfg(feature = "test-support")]
    pub fn take_activation_target_source_views() -> usize {
        ACTIVATION_TARGET_SOURCE_VIEWS.replace(0)
    }

    fn activation_target_source_view(&self, id: CardId) -> ObjectView {
        legality_work::relation_reads(1);
        #[cfg(feature = "test-support")]
        ACTIVATION_TARGET_SOURCE_VIEWS.set(ACTIVATION_TARGET_SOURCE_VIEWS.get().saturating_add(1));
        self.object_view(id)
    }

    pub(super) fn controlled_ability_target_acquired(
        &mut self,
        item: &SpellView,
        bound: BoundTarget,
        observers: Option<&OnceCell<TargetObserverIndex>>,
    ) {
        if self.state.ability_target_sources.is_none() || item.kind == StackKind::Spell {
            return;
        }
        let qualified = match bound.target {
            Target::Player(_) => true,
            Target::Card(id) => bound
                .object
                .is_some_and(|object| self.on_battlefield(id) && self.object_ref(id) == object),
            Target::Spell(_) | Target::Stack(_) => false,
        };
        if !qualified {
            return;
        }
        // Copies can have a different controller from their source. A change of targets
        // observes the land's current characteristics, or its last known facts if it left.
        let land = item.source.and_then(|source| {
            let (name, controller) = if self.object_ref(source.id) == source.object {
                if !self.on_battlefield(source.id) || self.current_kinds(source.id) & 2 == 0 {
                    return None;
                }
                (
                    self.object_name(source.id),
                    self.state.objects[source.id as usize].controller,
                )
            } else if source.facts.battlefield && source.facts.kinds & 2 != 0 {
                (source.facts.name, source.facts.controller)
            } else {
                return None;
            };
            bound
                .object
                .filter(|object| self.is_creature(object.card))
                .map(|target| (name, controller, target))
        });
        let matches = |condition, source_controller, source| match condition {
            TriggerCondition::OtherCreatureTargetedByControlledLandAbility { name } => land
                .is_some_and(|(current_name, controller, target)| {
                    name == current_name && controller == source_controller && target != source
                }),
            TriggerCondition::ControlledAbilityTargetsPlayerOrPermanent => {
                source_controller == item.controller
            }
            _ => false,
        };
        if let Some(observers) = observers {
            let observers = observers.get_or_init(|| TargetObserverIndex::build(self));
            let mut rows = Vec::new();
            append_observers(
                &mut rows,
                &observers.controlled[item.controller.index()].controlled_abilities,
            );
            if let Some((name, controller, _)) = land
                && let Some(land_rows) = observers.controlled[controller.index()]
                    .named_land_abilities
                    .get(name)
            {
                append_observers(&mut rows, land_rows);
            }
            linear::order(&mut rows, |row| {
                ((row.source_order as u128) << 64) | row.slot as u128
            });
            let mut cached: Option<ObjectView> = None;
            for row in rows {
                if matches(
                    row.condition,
                    self.state.objects[row.source as usize].controller,
                    self.object_ref(row.source),
                ) {
                    if cached.as_ref().is_none_or(|view| view.id != row.source) {
                        cached = Some(self.activation_target_source_view(row.source));
                    }
                    self.queue_activation_target_observer(
                        item,
                        bound,
                        cached.as_ref().or_rollback("observer view"),
                        row.slot,
                        row.condition,
                    );
                }
            }
            return;
        }

        let sources: Vec<_> = self
            .state
            .ability_target_sources
            .iter()
            .flat_map(|rows| legality_work::rows(rows).iter().copied())
            .filter(|&id| {
                let controller = self.state.objects[id as usize].controller;
                self.on_battlefield(id)
                    && self.has_trigger(id, |ability| {
                        matches(ability.condition.event(), controller, self.object_ref(id))
                    })
            })
            .map(|id| self.activation_target_source_view(id))
            .collect();
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                let condition = ability.condition.event();
                if matches(condition, source.controller, source.reference) {
                    self.queue_activation_target_observer(item, bound, &source, index, condition);
                }
            }
        }
    }

    fn queue_activation_target_observer(
        &mut self,
        item: &SpellView,
        bound: BoundTarget,
        source: &ObjectView,
        index: usize,
        condition: TriggerCondition,
    ) {
        if !self.queue_trigger(source, index) {
            return;
        }
        let packet = self.state.pending_trigger_mut();
        let ability = item.semantic_stack_reference();
        // The old templates refer to different primary objects. Preserve
        // their event-object order when merging their registration buckets.
        if condition == TriggerCondition::ControlledAbilityTargetsPlayerOrPermanent {
            packet.refer_sources(ability);
            packet.refer_objects(bound.object);
        } else {
            packet.refer_objects(bound.object);
            packet.refer_sources(ability);
        }
    }

    pub(super) fn backup_target_acquired(&mut self, item: &SpellView, bound: BoundTarget) {
        if !item.is_backup() || self.state.ability_target_sources.is_none() {
            return;
        }
        let Some(recipient) = bound.object else {
            return;
        };
        if !self.on_battlefield(recipient.card)
            || self.object_ref(recipient.card) != recipient
            || !self.is_creature(recipient.card)
        {
            return;
        }
        let controller = self.state.objects[recipient.card as usize].controller;
        let sources = self
            .state
            .ability_target_sources
            .iter()
            .flat_map(|rows| rows.iter().copied())
            .filter(|&id| {
                self.on_battlefield(id)
                    && self.state.objects[id as usize].controller == controller
                    && self.has_trigger(id, |ability| {
                        ability.condition.event()
                            == TriggerCondition::ControlledCreatureTargetedByBackup
                    })
            })
            .map(|id| self.object_view(id))
            .collect::<Vec<_>>();
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::ControlledCreatureTargetedByBackup
                    && self.queue_trigger(&source, index)
                {
                    let packet = self.state.pending_trigger_mut();
                    packet.related_stack = Some(StackLink {
                        id: item.id,
                        controller: item.controller,
                    });
                    packet.refer_objects([recipient]);
                }
            }
        }
    }

    fn controller_of_targeted_player_or_permanent(&self, bound: BoundTarget) -> Option<Player> {
        match bound.target {
            Target::Player(player) => Some(player),
            Target::Card(id)
                if bound.object.is_some_and(|object| {
                    self.on_battlefield(id) && self.object_ref(id) == object
                }) =>
            {
                Some(self.state.objects[id as usize].controller)
            }
            _ => None,
        }
    }

    /// Dispatch a newly targeted player, permanent or creature spell to its controller’s observers.
    pub(super) fn controlled_target_acquired(
        &mut self,
        item: &SpellView,
        bound: BoundTarget,
        controller_already_targeted: bool,
        observers: Option<&OnceCell<TargetObserverIndex>>,
    ) {
        let Some(sources) = &self.state.ability_target_sources else {
            return;
        };
        let target = match bound.target {
            Target::Player(player) => Some((player, false)),
            Target::Card(id)
                if bound
                    .object
                    .is_some_and(|r| self.on_battlefield(id) && self.object_ref(id) == r) =>
            {
                let frozen = observers.and_then(|index| {
                    index
                        .get_or_init(|| TargetObserverIndex::build(self))
                        .target_view(self.object_ref(id))
                });
                Some((
                    self.state.objects[id as usize].controller,
                    frozen.map_or_else(|| self.is_creature(id), ObjectView::is_creature),
                ))
            }
            Target::Spell(_) | Target::Stack(_) => self
                .bound_stack_item(&bound)
                .filter(|target| {
                    target.kind == StackKind::Spell
                        && target.source.is_some_and(|source| {
                            self.spell_face_kinds(source.object, source.card) & CREATURE_KIND != 0
                        })
                })
                .map(|target| (target.controller, true)),
            _ => None,
        };
        let Some((controller, creature)) = target else {
            return;
        };
        let opponent = item.controller != controller;
        let permanent = matches!(bound.target, Target::Card(_));
        let opposing_creature = opponent
            && permanent
            && creature
            && !matches!(item.kind, StackKind::InherentRule { .. });
        let instant_sorcery = permanent
            && item.kind == StackKind::Spell
            && item.source.is_some_and(|source| {
                self.spell_face_kinds(source.object, source.card) & INSTANT_OR_SORCERY != 0
            });
        // A creature type can also occur on a noncreature Kindred permanent.
        if !opponent && (!permanent || !creature && !instant_sorcery) {
            return;
        }
        if let Some(observer_index) = observers {
            let rows = observer_index
                .get_or_init(|| TargetObserverIndex::build(self))
                .controlled[controller.index()]
            .qualifying(
                self,
                TargetObservation {
                    target: bound.target,
                    kind: item.kind,
                    opponent,
                    creature,
                    instant_sorcery,
                    first_for_controller: !controller_already_targeted,
                },
            );
            let mut view: Option<ObjectView> = None;
            for row in rows {
                if row.condition == TriggerCondition::OpponentTargetsControllerOrOtherPermanent
                    && permanent
                    && bound.object == Some(self.object_ref(row.source))
                {
                    continue;
                }
                let source = if view.as_ref().is_some_and(|source| source.id == row.source) {
                    view.as_ref().or_rollback("target observer view")
                } else {
                    view.insert(self.object_view(row.source))
                };
                self.queue_controlled_target_observer(item, bound, source, row.slot, row.condition);
            }
            return;
        }
        let ids = sources.as_slice();
        legality_work::relation_reads(ids.len());
        let sources: Vec<_> = legality_work::rows(ids)
            .iter()
            .filter(|&&id| {
                self.on_battlefield(id)
                    && (self.state.objects[id as usize].controller == controller
                        || opposing_creature
                            && self.state.objects[id as usize].controller == item.controller
                            && self.has_trigger(id, |ability| {
                                ability.condition.event() == TriggerCondition::ControlledSpellOrAbilityTargetsOpposingCreature
                            }))
                    && (!matches!(bound.target, Target::Player(_))
                        || self.has_trigger(id, |ability| {
                            matches!(
                                ability.condition.event(),
                                TriggerCondition::OpponentTargetsController
                                    | TriggerCondition::OpponentTargetsControllerOrOtherPermanent
                                    | TriggerCondition::OpponentTargetsControllerOrPermanents
                            )
                        }))
            })
            .map(|&id| self.object_view(id))
            .collect();
        let recipient_types = OnceCell::new();
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                let event = ability.condition.event();
                if event == TriggerCondition::ControlledSpellOrAbilityTargetsOpposingCreature {
                    if opposing_creature && source.controller == item.controller {
                        self.queue_controlled_target_observer(item, bound, &source, index, event);
                    }
                    continue;
                }
                if source.controller != controller {
                    continue;
                }
                let matched = match event {
                    TriggerCondition::ControlledTypeTargetedByInstantSorcery(types) => {
                        instant_sorcery
                            && matches!(bound.target, Target::Card(id) if {
                                let live = recipient_types.get_or_init(|| self.granted_subtypes(id));
                                let card = self.state.objects[id as usize].card;
                                types.iter().any(|kind| live.has(card, kind.name()))
                            })
                    }
                    TriggerCondition::ControlledCreatureSubtypeTargeted(subtype) => {
                        creature
                            && !matches!(item.kind, StackKind::InherentRule { .. })
                            && matches!(bound.target, Target::Card(id) if self.has_subtype(id, subtype))
                    }
                    TriggerCondition::ControlledCreatureTargetedBySpell => {
                        creature && permanent && item.kind == StackKind::Spell
                    }
                    TriggerCondition::OpponentTargetsControlledCreatureOfSubtype(subtype) => {
                        opposing_creature
                            && matches!(bound.target, Target::Card(id) if {
                                let live = recipient_types.get_or_init(|| self.granted_subtypes(id));
                                live.has(self.state.objects[id as usize].card, subtype)
                            })
                    }
                    TriggerCondition::OpponentTargetsControlledCreature => {
                        opponent && creature && permanent
                    }
                    TriggerCondition::OpponentSpellTargetsControlledCreatureWithCounter(kind) => {
                        opponent
                            && creature
                            && item.kind == StackKind::Spell
                            && matches!(bound.target, Target::Card(id) if self.counter_count(id, kind) > 0)
                    }
                    TriggerCondition::OpponentTargetsControlledCreatureOrSpell => {
                        opponent && creature
                    }
                    TriggerCondition::OpponentTargetsControlledPermanent => opponent && permanent,
                    TriggerCondition::OpponentTargetsControlledPermanentOfSubtype(subtype) => {
                        opponent
                            && !matches!(item.kind, StackKind::InherentRule { .. })
                            && matches!(bound.target, Target::Card(id) if {
                                let live = recipient_types.get_or_init(|| self.granted_subtypes(id));
                                live.has(self.state.objects[id as usize].card, subtype)
                            })
                    }
                    TriggerCondition::OpponentTargetsController => {
                        opponent
                            && !matches!(item.kind, StackKind::InherentRule { .. })
                            && matches!(bound.target, Target::Player(_))
                    }
                    TriggerCondition::OpponentTargetsControllerOrPermanents => {
                        opponent
                            && (permanent || matches!(bound.target, Target::Player(_)))
                            && !controller_already_targeted
                    }
                    TriggerCondition::OpponentTargetsControllerOrOtherPermanent => {
                        opponent
                            && (matches!(bound.target, Target::Player(_))
                                || permanent && bound.object != Some(source.reference))
                    }
                    _ => false,
                };
                if matched {
                    self.queue_controlled_target_observer(item, bound, &source, index, event);
                }
            }
        }
    }

    fn queue_controlled_target_observer(
        &mut self,
        item: &SpellView,
        bound: BoundTarget,
        source: &ObjectView,
        index: usize,
        event: TriggerCondition,
    ) {
        if !self.queue_trigger(source, index) {
            return;
        }
        let packet = self.state.pending_trigger_mut();
        if matches!(
            event,
            TriggerCondition::ControlledCreatureSubtypeTargeted(_)
                | TriggerCondition::ControlledTypeTargetedByInstantSorcery(_)
        ) {
            packet.entering_object = bound.object;
        }
        if matches!(
            event,
            TriggerCondition::OpponentTargetsControllerOrPermanents
                | TriggerCondition::OpponentTargetsControlledPermanentOfSubtype(_)
        ) {
            packet.event_player = Some(item.controller);
        }
        if matches!(
            event,
            TriggerCondition::OpponentTargetsController
                | TriggerCondition::OpponentTargetsControlledCreatureOfSubtype(_)
                | TriggerCondition::OpponentTargetsControllerOrOtherPermanent
                | TriggerCondition::OpponentTargetsControllerOrPermanents
        ) {
            packet.related_stack = Some(StackLink {
                id: item.id,
                controller: item.controller,
            });
        }
        if matches!(
            event,
            TriggerCondition::OpponentTargetsControlledCreatureOrSpell
                | TriggerCondition::OpponentTargetsControlledCreatureOfSubtype(_)
                | TriggerCondition::OpponentTargetsControllerOrOtherPermanent
        ) {
            // These abilities refer to the stack object that acquired the target.
            packet.refer_sources(item.semantic_stack_reference());
            packet.refer_objects(bound.object);
        } else {
            packet.refer_objects(bound.object);
            packet.refer_sources(item.semantic_stack_reference());
        }
    }

    pub(super) fn target_becomes_bound(&mut self, item: &SpellView, bound: BoundTarget) {
        let mut previous = PreviousTargetAcquisitions::default();
        let controller = self
            .state
            .ability_target_sources
            .is_some()
            .then(|| self.controller_of_targeted_player_or_permanent(bound))
            .flatten();
        for &old in legality_work::rows(&item.targets) {
            previous.binding |= old.target == bound.target && old.object == bound.object;
            previous.object |= bound.object.is_some() && old.object == bound.object;
            if let Some(controller) = controller
                && !previous.controller
            {
                previous.controller =
                    self.controller_of_targeted_player_or_permanent(old) == Some(controller);
            }
        }
        let observers = std::cell::OnceCell::new();
        if !previous.object && matches!(bound.target, Target::Card(_)) {
            TargetObserverIndex::prepare_target_grants(
                self,
                item.controller,
                bound.object.into_iter(),
                &observers,
            );
        }
        let shared = (observers.get().is_some()
            || (self.state.attachment_sources.len() > 1
                && self.state.ability_target_sources.is_some()))
        .then_some(&observers);
        self.target_acquisition_event(item, bound, previous, shared, None);
        if let Some(index) = observers.get() {
            index.finish(self);
        }
    }

    /// Commit only final entity acquisitions, independent of target group/slot.
    /// A new copied ability uses an empty previous set, exactly like a new spell.
    pub(super) fn acquire_stack_target_set(
        &mut self,
        item: &SpellView,
        previous: &[BoundTarget],
        shared_observers: Option<&OnceCell<TargetObserverIndex>>,
    ) {
        // A copy cohort can share a single lazy observer index. A standalone
        // acquisition with one target can use the existing direct dispatch.
        let local_observers = OnceCell::new();

        let mut bindings = linear::IdMap::<linear::IdSet>::default();
        let mut objects = linear::IdSet::default();
        legality_work::relation_reads(previous.len() + item.targets.len());
        for bound in legality_work::rows(previous) {
            bindings
                .entry(linear::target(bound.target))
                .insert(linear::identity(bound.object));
            if bound.object.is_some() {
                objects.insert(linear::identity(bound.object));
            }
        }
        if shared_observers.is_none() {
            TargetObserverIndex::prepare_target_grants(
                self,
                item.controller,
                legality_work::rows(&item.targets)
                    .iter()
                    .filter(|b| matches!(b.target, Target::Card(_)))
                    .filter_map(|b| b.object)
                    .filter(|&object| !objects.contains(linear::identity(Some(object)))),
                &local_observers,
            );
        }
        let has_observers = self.state.ability_target_sources.is_some();
        let observers = shared_observers.or_else(|| {
            (local_observers.get().is_some()
                || ((item.targets.len() > 1 || self.state.attachment_sources.len() > 1)
                    && has_observers))
                .then_some(&local_observers)
        });
        // Trigger dispatch can enqueue packets but does not change attachments,
        // live controllers, or registered sources within this acquisition batch.
        let mut acquired_controllers = [false; 2];
        let mut history_updates = Vec::new();
        for &bound in legality_work::rows(&item.targets) {
            let object = linear::identity(bound.object);
            if !bindings.entry(linear::target(bound.target)).insert(object) {
                continue;
            }
            let controller = has_observers
                .then(|| self.controller_of_targeted_player_or_permanent(bound))
                .flatten();
            let history = PreviousTargetAcquisitions {
                binding: false,
                object: bound.object.is_some() && !objects.insert(object),
                controller: controller.is_some_and(|player| acquired_controllers[player.index()]),
            };
            self.target_acquisition_event(
                item,
                bound,
                history,
                observers,
                Some(&mut history_updates),
            );
            if let Some(controller) = controller {
                acquired_controllers[controller.index()] = true;
            }
        }
        // Each exact object can acquire this spell only once, even across
        // groups. Every first-target test therefore reads the prior history.
        // Commit the new bits in a single mutable borrow of the shared arena.
        if !history_updates.is_empty() {
            let objects = &mut *self.state.objects;
            for &id in legality_work::rows(&history_updates) {
                objects[id as usize]
                    .turn_history
                    .record_target(item.controller);
            }
        }
        if let Some(index) = local_observers.get() {
            index.finish(self);
        }
    }
}
