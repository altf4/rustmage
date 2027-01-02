//! Exact-object death returns and source-independent next-end-step returns.
use super::*;
use crate::cards::{CreatureType, ReturnDeathFilter, ReturnKind, ReturnSpec};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn capture_event_return(&mut self, event: &ZoneChange, program: &[Instruction]) {
        let Some(spec) = program.iter().find_map(|&op| match op {
            Instruction::ReturnEventCard(spec) => Some(spec),
            Instruction::ReturnEventCardToHand => Some(ReturnSpec::OWNER),
            Instruction::ReturnFromDeath(spec)
                if self.return_link.is_none() && event.destination == Zone::Graveyard =>
            {
                Some(spec)
            }
            _ => None,
        }) else {
            return;
        };
        if event.destination != Zone::Graveyard
            && program.iter().any(|i| {
                matches!(
                    i,
                    Instruction::May {
                        condition: crate::cards::OptionalCondition::EventCardCanReturnFromGraveyard,
                        ..
                    }
                )
            })
        {
            return;
        }
        let controller = if spec.under_controller {
            self.controller
        } else {
            event.before.owner
        };
        self.return_link = Some(Box::new(ReturnLinkView::from_event(
            event,
            controller,
            None,
            spec.tapped,
            false,
        )));
    }
}

/// Flat companion in one delayed return event; groups cannot nest.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ReturnCardView {
    pub object: ObjectRef,
    pub zone: Zone,
    pub controller: Player,
    pub counter: Option<(CounterKind, u64)>,
    #[serde(skip_serializing_if = "is_false")]
    pub tapped: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ReturnLinkView {
    /// A hidden exact exile result, omitted from public packet projections.
    #[serde(skip)]
    pub(super) private: bool,
    /// Exile this exact returned permanent at the next end step.
    #[serde(skip_serializing_if = "is_false")]
    pub exile_after: bool,
    /// Move an exact battlefield arrival to its owner’s hand as the delayed trigger resolves.
    #[serde(skip_serializing_if = "is_false")]
    pub to_owner_hand: bool,
    /// The first card retains the legacy singleton shape; companions share ONE trigger.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[allow(
        clippy::box_collection,
        reason = "Cold groups retain a single pointer in legacy singleton links"
    )]
    pub additional_returning: Option<Box<Vec<ReturnCardView>>>,
    pub object: ObjectRef,
    pub zone: Zone,
    pub controller: Player,
    pub counter: Option<(CounterKind, u64)>,
    /// Instruction-level tapped entry, retained through suspended departure choices.
    #[serde(skip_serializing_if = "is_false")]
    pub tapped: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ReturnLinkView {
    pub(super) fn from_event(
        event: &ZoneChange,
        controller: Player,
        counter: Option<(CounterKind, u64)>,
        tapped: bool,
        exile_after: bool,
    ) -> Self {
        let additional_returning = (event.objects_after().count() > 1).then(|| {
            Box::new(
                event
                    .objects_after()
                    .filter(|&object| object != event.after)
                    .map(|object| ReturnCardView {
                        object,
                        zone: event.destination,
                        controller,
                        counter,
                        tapped,
                    })
                    .collect(),
            )
        });
        Self {
            private: false,
            exile_after,
            to_owner_hand: false,
            additional_returning,
            object: event.after,
            zone: event.destination,
            controller,
            counter,
            tapped,
        }
    }
    pub(super) fn serialize_private_return<S: serde::Serializer>(
        link: &Option<Box<Self>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        link.as_deref()
            .filter(|link| !link.private)
            .serialize(serializer)
    }

    fn cards(&self) -> impl Iterator<Item = ReturnCardView> + '_ {
        std::iter::once(self.card()).chain(
            self.additional_returning
                .iter()
                .flat_map(|rows| rows.iter().copied()),
        )
    }
    fn set_recipient_values(&mut self, controller: Player, counter: Option<(CounterKind, u64)>) {
        self.controller = controller;
        self.counter = counter;
        for card in self
            .additional_returning
            .iter_mut()
            .flat_map(|rows| rows.iter_mut())
        {
            card.controller = controller;
            card.counter = counter;
        }
    }
    fn card(&self) -> ReturnCardView {
        ReturnCardView {
            object: self.object,
            zone: self.zone,
            controller: self.controller,
            counter: self.counter,
            tapped: self.tapped,
        }
    }
    pub(super) fn companions_bytes(&self) -> usize {
        self.additional_returning.as_ref().map_or(0, |rows| {
            std::mem::size_of::<Vec<ReturnCardView>>()
                + rows.len() * std::mem::size_of::<ReturnCardView>()
        })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn is_false(value: &bool) -> bool {
    !value
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DelayedReturnView {
    #[serde(skip_serializing_if = "is_false")]
    pub own_end_step: bool,
    /// The explicit turn owner for this return, independent of the trigger's controller.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_step_player: Option<Player>,
    pub id: u64,
    pub source: ObjectRef,
    pub source_card: Card,
    pub controller: Player,
    pub returning: ReturnLinkView,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DelayedReturn {
    pub view: DelayedReturnView,
    pub item: SpellView,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ImmediateBlink {
    pub rows: legality_work::Rows<ReturnLinkView>,
    pub attacking: bool,
    pub capture_entry: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
enum BlinkControl {
    Owner,
    Controller(Player),
    Attacking(Player),
}

/// The recipients of copiable values captured before a target's departure.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExileCopyRecipient {
    ControlledSubtype(&'static str),
    Source(ObjectRef),
}

/// A suspended instruction's follow-up after all effects of a departure finish.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ExileContinuation {
    Blink(ImmediateBlink),
    Copy {
        recipient: ExileCopyRecipient,
        recipe: CopyRecipe,
        returning: ReturnLinkView,
    },
}

impl ExileContinuation {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + match self {
                Self::Blink(blink) => {
                    std::mem::size_of_val(blink.rows.as_slice())
                        + blink
                            .rows
                            .iter()
                            .map(ReturnLinkView::companions_bytes)
                            .sum::<usize>()
                }
                Self::Copy { returning, .. } => returning.companions_bytes(),
            }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn modification(kind: ReturnKind) -> Option<(&'static [&'static str], Keywords)> {
    match kind {
        ReturnKind::Demon => Some((&["Demon"], Keywords::NONE)),
        ReturnKind::Angel => Some((&["Angel"], Keywords::FLYING)),
        ReturnKind::HeroFinality => Some((&["Hero"], Keywords::NONE)),
        ReturnKind::AdditionalCreatureTypes(types) => Some((types, Keywords::NONE)),
        ReturnKind::Characteristics(addition) => Some((addition.creature_types, Keywords::NONE)),
        ReturnKind::Revival
        | ReturnKind::FlyingRobot
        | ReturnKind::Treasure
        | ReturnKind::WithoutAbilities
        | ReturnKind::SkeletonWithoutAbilities
        | ReturnKind::Persist => None,
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn apply_skeleton_return(
    roles: &mut roles::RoleState,
    recipient: ObjectRef,
    source: ObjectRef,
) {
    let timestamp = roles.next_timestamp();
    roles
        .creature_types
        .push(subtypes::CreatureTypesEffectView {
            recipient,
            source,
            types: &["Skeleton"],
            additional: true,
            until_cleanup: false,
            timestamp,
        });
    roles
        .resolved_ability_modifications
        .push(ResolvedAbilityModificationView {
            recipient,
            source,
            keywords: Keywords::NONE,
            timestamp,
        });
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn return_death_matches(
        &self,
        filter: ReturnDeathFilter,
        source: &ObjectView,
        event: &ZoneChange,
    ) -> bool {
        let before = &event.before;
        match filter {
            ReturnDeathFilter::ControlledCreatureWithoutKeyword(keyword) => {
                before.is_creature()
                    && source.controller == before.controller
                    && !before.keywords.contains(keyword)
            }
            ReturnDeathFilter::SourceCounter { kind, minimum } => {
                source.reference == before.reference && before.counters.get(kind) >= minimum
            }
            ReturnDeathFilter::SourceNonDemon => {
                before.is_creature()
                    && source.reference == before.reference
                    && !before.has_subtype("Demon")
            }
            ReturnDeathFilter::SourceWithoutCounter(kind) => {
                before.is_creature()
                    && source.reference == before.reference
                    && before.counters.get(kind) == 0
            }
            ReturnDeathFilter::SourceWithoutCounters => {
                source.reference == before.reference && !before.counters.has_any()
            }
            ReturnDeathFilter::OwnedCreature => {
                before.is_creature() && before.owner == source.controller
            }
            ReturnDeathFilter::Creature(relation) => {
                before.is_creature() && relation.matches(source.controller, before.controller)
            }
            ReturnDeathFilter::SourceRevival => {
                before.is_creature()
                    && source.reference == before.reference
                    && before.counters.get(CounterKind::Revival) > 0
            }
            ReturnDeathFilter::ControlledSubtype(subtype) => {
                before.controller == source.controller && before.has_subtype(subtype)
            }
            ReturnDeathFilter::OpposingNontokenCreature => {
                before.is_creature() && before.controller != source.controller && !before.is_token()
            }
            ReturnDeathFilter::ControlledNontokenNonAngel => {
                before.is_creature()
                    && before.controller == source.controller
                    && !before.is_token()
                    && !before.has_subtype("Angel")
            }
        }
    }
    /// Both the grantor and recipient are from the same pre-departure world.
    /// Reading live providers here would lose grants during simultaneous deaths.
    pub(super) fn controlled_creature_death_triggers(
        &mut self,
        event: &ZoneChange,
        sources: &[ObjectView],
    ) {
        use crate::cards::StaticAbilityFragment;
        let recipient = &event.before;
        if !event.moved
            || recipient.zone != Zone::Battlefield
            || event.destination != Zone::Graveyard
            || !recipient.is_creature()
        {
            return;
        }
        for provider in sources {
            if provider.zone != Zone::Battlefield || provider.controller != recipient.controller {
                continue;
            }
            for fragment in provider.card.static_fragments() {
                let (ability, other, nontoken) = match *fragment {
                    StaticAbilityFragment::ControlledCreatureTrigger {
                        ability,
                        other,
                        nontoken,
                    } => (ability, other, nontoken),
                    StaticAbilityFragment::ControlledArtifactCreatureTrigger { ability }
                        if recipient.kinds & 16 != 0 =>
                    {
                        (ability, false, false)
                    }
                    _ => continue,
                };
                if (other && provider.reference == recipient.reference)
                    || (nontoken && recipient.is_token())
                    || !recipient.grant_available(provider.reference, provider.card, ability, None)
                {
                    continue;
                }
                let index = usize::from(ability);
                let trigger = provider.card.triggers()[index];
                let TriggerCondition::ReturnDeath(filter) = trigger.condition.event() else {
                    continue;
                };
                if !trigger.condition.is_granted()
                    || !self.return_death_matches(filter, recipient, event)
                {
                    continue;
                }
                let grant = Box::new(AttachmentTriggerView {
                    grantor: provider.reference,
                    granting_card: provider.card,
                    recipient: recipient.reference,
                    defender: None,
                    static_origin: None,
                    granted: true,
                    origin: provider.copied_grant_origin(),
                });
                if self.queue_zone_trigger_from(recipient, index, event, Some(grant)) {
                    self.capture_battlefield_departure_facts(event, trigger.program);
                    self.capture_return_death(event, filter);
                }
            }
        }
    }
    pub(super) fn capture_return_death(&mut self, event: &ZoneChange, filter: ReturnDeathFilter) {
        let trigger = self.state.pending_trigger_mut();
        if matches!(filter, ReturnDeathFilter::Creature(_)) {
            trigger.event_player = Some(event.before.controller);
        }
        trigger.return_link = Some(Box::new(ReturnLinkView::from_event(
            event,
            event.before.owner,
            Some((
                CounterKind::Revival,
                event.before.counters.get(CounterKind::Revival),
            )),
            false,
            false,
        )));
    }
    pub(super) fn return_event_card_to_hand(&mut self, item: &SpellView) {
        let Some(link) = &item.return_link else {
            return;
        };
        let returning: Vec<_> = link
            .cards()
            .filter(|&card| {
                matches!(card.zone, Zone::Graveyard | Zone::Exile) && self.can_follow_return(card)
            })
            .map(|card| card.object.card)
            .collect();
        let events = self.move_objects_raw(&returning, Zone::Hand);
        self.finish_zone_events(&events, &[]);
    }
    pub(super) fn register_delayed_return(&mut self, item: &SpellView, returning: ReturnLinkView) {
        self.register_delayed_return_at(item, returning, None);
    }

    fn register_delayed_return_at(
        &mut self,
        item: &SpellView,
        returning: ReturnLinkView,
        end_step_player: Option<Player>,
    ) {
        let Some(source) = item.source else {
            return;
        };
        let mut packet = item.clone();
        if returning.to_owner_hand {
            packet.cast = None;
            packet.is_copy = false;
        }
        let view = DelayedReturnView {
            own_end_step: false,
            end_step_player,
            id: self.next_stack_id(),
            source: source.object,
            source_card: source.card,
            controller: item.controller,
            returning,
        };
        packet.targets.clear();
        packet.clear_initiating_event_references();
        self.state
            .delayed_returns
            .get_or_insert_with(Default::default)
            .push(DelayedReturn { view, item: packet });
    }
    pub(super) fn exile_small_return_until_end_step(&mut self, item: &SpellView) {
        let target = item.targets.iter().find_map(|bound| match bound.target {
            Target::Card(id) if self.same_target_object(*bound) && self.on_battlefield(id) => {
                Some(id)
            }
            _ => None,
        });
        let Some(id) = target else { return };
        let small = ability_world::CharacteristicWorld::mana_value(self, id) <= 3;
        let capture_entry = self.take_blink_entry_capture();
        let events = self.move_objects_raw(&[id], Zone::Exile);
        let returning = events
            .iter()
            .filter(|event| {
                small && event.moved && event.destination == Zone::Exile && event.was_card
            })
            .map(|event| ReturnLinkView::from_event(event, item.controller, None, true, true))
            .collect();
        self.state.active_resolution_mut().exile_continuation =
            Some(Box::new(ExileContinuation::Blink(ImmediateBlink {
                rows: returning,
                attacking: false,
                capture_entry,
            })));
        self.finish_zone_events(&events, &[]);
    }
    /// Ability presence on a permanent is independent of where the ability can be activated.
    pub(super) fn permanent_has_unearth(&self, id: CardId) -> bool {
        if !self.on_battlefield(id) {
            return false;
        }
        let has_unearth = |ability: &crate::cards::ActivatedAbility| {
            ability.origin == crate::cards::ActivationOrigin::Graveyard
                && ability.program == [Instruction::Unearth]
        };
        let abilities = ability_evaluation::evaluate_abilities(self);
        let row = &abilities.result.objects[id as usize];
        let card = self.state.objects[id as usize].card;
        if row.printed
            && card
                .activations()
                .iter()
                .enumerate()
                .any(|(index, ability)| {
                    has_unearth(ability) && !card.activation_is_template(index as u16)
                })
        {
            return true;
        }
        if self
            .state
            .self_granted_abilities
            .as_ref()
            .is_some_and(|grants| {
                grants.iter().any(|grant| {
                    grant.recipient == self.object_ref(id)
                        && row.self_grants.contains(&grant.timestamp)
                        && grant
                            .kind
                            .activation()
                            .is_some_and(|index| has_unearth(grant.granting_card.activation(index)))
                })
            })
        {
            return true;
        }
        row.grants.iter().any(|grant| {
            matches!(grant.kind, ability_order::GrantedAbilityKind::ActivatedTemplate(index)
                if has_unearth(grant.granting_card.activation(index)))
        }) || borrowed_activations::abilities(self, id)
            .iter()
            .any(|grant| has_unearth(grant.rules()))
    }

    pub(super) fn unearth_source(&mut self, item: &SpellView) {
        if let Some(source) = item.source {
            self.unearth_card(item, source.object);
        }
    }

    pub(super) fn unearth_target(&mut self, item: &SpellView) {
        if let Some(target) = item.targets.first().and_then(|bound| bound.object) {
            self.unearth_card(item, target);
        }
    }

    fn unearth_card(&mut self, item: &SpellView, object: ObjectRef) {
        let Some(source) = item.source else { return };
        let card = &self.state.objects[object.card as usize];
        if card.zone != Zone::Graveyard
            || self.object_ref(object.card) != object
            || card.owner != item.controller
            || !card.is_card()
        {
            return;
        }
        let mut movement = self.entry_move(object.card, Zone::Battlefield, false);
        movement.controller = item.controller;
        movement.keywords_after = Some((source.object, Keywords::HASTE));
        movement.keywords_after_permanent = true;
        movement.exile_on_exit = true;
        movement.delayed_return_exile = Some(Box::new(item.clone()));
        self.stage_entries(vec![movement], None);
    }

    /// Register only an actually successful return, after its replacement choices.
    pub(super) fn register_delayed_return_to_owner_hand(
        &mut self,
        item: &SpellView,
        object: ObjectRef,
    ) {
        self.register_delayed_return(
            item,
            ReturnLinkView {
                private: false,
                exile_after: false,
                to_owner_hand: true,
                additional_returning: None,
                object,
                zone: Zone::Battlefield,
                controller: self.state.objects[object.card as usize].owner,
                counter: None,
                tapped: false,
            },
        );
    }

    pub(super) fn register_delayed_return_exile(&mut self, item: &SpellView, object: ObjectRef) {
        self.register_delayed_return(
            item,
            ReturnLinkView {
                private: false,
                exile_after: true,
                to_owner_hand: false,
                additional_returning: None,
                object,
                zone: Zone::Battlefield,
                controller: item.controller,
                counter: None,
                tapped: false,
            },
        );
    }
    /// Exile as one movement batch, then return only the resulting exact physical cards.
    /// Entry counters join the existing replacement event before battlefield entry.
    pub(super) fn blink_immediately(
        &mut self,
        item: &SpellView,
        counter: Option<(CounterKind, u64)>,
        tapped: bool,
    ) {
        self.blink_immediately_inner(item, counter, tapped, BlinkControl::Owner, false, None);
    }
    pub(super) fn blink_immediately_under_controller(&mut self, item: &SpellView, tapped: bool) {
        self.blink_immediately_inner(
            item,
            None,
            tapped,
            BlinkControl::Controller(item.controller),
            true,
            None,
        );
    }
    pub(super) fn blink_immediately_attacking(&mut self, item: &SpellView) {
        self.blink_immediately_inner(
            item,
            None,
            true,
            BlinkControl::Attacking(item.controller),
            true,
            None,
        );
    }
    pub(super) fn blink_following_public_move(&mut self, item: &SpellView) {
        self.blink_immediately_inner(item, None, false, BlinkControl::Owner, true, None);
    }
    pub(super) fn blink_following_public_move_remember_exile(
        &mut self,
        item: &SpellView,
        kind: CreatureType,
    ) {
        self.blink_immediately_inner(item, None, false, BlinkControl::Owner, true, Some(kind));
    }
    fn blink_immediately_inner(
        &mut self,
        item: &SpellView,
        counter: Option<(CounterKind, u64)>,
        tapped: bool,
        control: BlinkControl,
        follow_public_move: bool,
        remember_exiled_type: Option<CreatureType>,
    ) {
        let mut ids = Vec::new();
        for &bound in &item.targets {
            if let Target::Card(id) = bound.target
                && self.same_target_object(bound)
                && self.on_battlefield(id)
                && !ids.contains(&id)
            {
                ids.push(id);
            }
        }
        self.blink_battlefield_objects(
            &ids,
            counter,
            tapped,
            control,
            follow_public_move,
            remember_exiled_type,
        );
    }

    pub(super) fn blink_source_under_opponent(&mut self, item: &SpellView) {
        let Some(source) = item.source.filter(|source| {
            self.on_battlefield(source.id) && self.object_ref(source.id) == source.object
        }) else {
            return;
        };
        self.blink_battlefield_objects(
            &[source.id],
            None,
            false,
            BlinkControl::Controller(item.controller.other()),
            false,
            None,
        );
    }

    pub(super) fn blink_battlefield_objects_immediately(&mut self, ids: &[CardId]) {
        self.blink_battlefield_objects(ids, None, false, BlinkControl::Owner, false, None);
    }

    fn blink_battlefield_objects(
        &mut self,
        ids: &[CardId],
        counter: Option<(CounterKind, u64)>,
        tapped: bool,
        control: BlinkControl,
        follow_public_move: bool,
        remember_exiled_type: Option<CreatureType>,
    ) {
        let capture_entry = self.take_blink_entry_capture();
        let events = self.move_objects_raw(ids, Zone::Exile);
        if let Some(kind) = remember_exiled_type {
            let count = events
                .iter()
                .filter(|event| {
                    event.moved
                        && event.destination == Zone::Exile
                        && event.before.has_subtype(kind.name())
                })
                .count();
            self.state.active_resolution_mut().moved_count =
                Some(u64::try_from(count).capacity("blink exile count exhausted"));
        }
        let returning = events
            .iter()
            .filter(|event| {
                event.moved
                    && event.was_card
                    && (event.destination == Zone::Exile
                        || follow_public_move
                            && matches!(event.destination, Zone::Graveyard | Zone::Command))
            })
            .map(|event| {
                ReturnLinkView::from_event(
                    event,
                    match control {
                        BlinkControl::Owner => event.before.owner,
                        BlinkControl::Controller(player) | BlinkControl::Attacking(player) => {
                            player
                        }
                    },
                    counter,
                    tapped,
                    false,
                )
            })
            .collect();
        // Departure events can themselves stage a choice-bearing linked return.
        // Keep our exact exiled incarnations owned until that entry batch finishes.
        let resolution = self.state.active_resolution_mut();
        resolution.exile_continuation = Some(Box::new(ExileContinuation::Blink(ImmediateBlink {
            rows: returning,
            attacking: matches!(control, BlinkControl::Attacking(_)),
            capture_entry,
        })));
        self.finish_zone_events(&events, &[]);
    }
    fn take_blink_entry_capture(&mut self) -> bool {
        self.state
            .resolving
            .as_mut()
            .and_then(|resolution| resolution.search_result.as_mut())
            .is_some_and(|frame| std::mem::take(&mut frame.capture_next_entry))
    }

    pub(super) fn resume_exile_continuation(&mut self) -> bool {
        let resolution = self.state.active_resolution_mut();
        let Some(continuation) = resolution.exile_continuation.take() else {
            return false;
        };
        match *continuation {
            ExileContinuation::Blink(blink) => self.resume_immediate_blink(blink),
            ExileContinuation::Copy {
                recipient,
                recipe,
                returning,
            } => {
                let item = resolution.item.clone();
                match recipient {
                    ExileCopyRecipient::ControlledSubtype(subtype) => {
                        self.copy_to_controlled_subtype(
                            item.controller,
                            subtype,
                            recipe,
                            CopyDeadline::NextEndStep,
                        );
                    }
                    ExileCopyRecipient::Source(source) => {
                        self.apply_temporary_copy(source, recipe, CopyDeadline::EndOfTurn);
                    }
                }
                self.register_delayed_return(&item, returning);
            }
        }
        true
    }

    fn resume_immediate_blink(&mut self, blink: ImmediateBlink) {
        let attacking = blink.attacking;
        let moves: Vec<_> = blink
            .rows
            .iter()
            .flat_map(|link| link.cards().map(|card| (card, link.exile_after)))
            .filter_map(|(row, exile_after)| {
                if !self.can_follow_return(row) {
                    return None;
                }
                let mut movement = self.entry_move(row.object.card, Zone::Battlefield, row.tapped);
                movement.controller = row.controller;
                movement.effect_counter = row.counter;
                movement.choose_attacking_defender = attacking;
                if exile_after {
                    movement.delayed_return_exile = self
                        .state
                        .resolving
                        .as_ref()
                        .map(|r| Box::new(r.item.clone()));
                }
                Some(movement)
            })
            .collect();
        if blink.capture_entry {
            let frame = self
                .state
                .resolving
                .as_mut()
                .or_rollback("active resolution")
                .search_result
                .as_mut()
                .or_rollback("pending blink owns an entry capture");
            frame.capture_next_entry = true;
            frame.blink_companions = moves
                .iter()
                .skip(1)
                .map(|movement| (movement.before.reference, None))
                .collect();
        }
        self.stage_entries(moves, None);
    }

    pub(super) fn exile_target_and_copy(
        &mut self,
        item: &SpellView,
        recipient: ExileCopyRecipient,
    ) {
        let Some(blueprint) = item.targets.iter().find_map(|bound| {
            bound.object.filter(|reference| {
                self.same_target_object(*bound) && self.on_battlefield(reference.card)
            })
        }) else {
            return;
        };

        let before = self.copiable_recipe(blueprint);
        let event = self.move_object_raw(blueprint.card, Zone::Exile);
        // The copy instruction uses battlefield LKI on departure, or the
        // creature's current copiable values if the move was prevented.
        let recipe = if event.moved {
            before
        } else {
            self.copiable_recipe(blueprint)
        };
        let mut returning =
            ReturnLinkView::from_event(&event, event.before.owner, None, false, false);
        if !event.moved || event.destination != Zone::Exile {
            // The delayed trigger still happens, with no exile object to return.
            returning.object = blueprint;
            returning.zone = Zone::Exile;
            returning.additional_returning = None;
        }
        // A linked return can suspend in an as-enters choice before the next
        // instruction. Retain the departing creature's exact copy and return data.
        self.state.active_resolution_mut().exile_continuation =
            Some(Box::new(ExileContinuation::Copy {
                recipient,
                recipe,
                returning,
            }));
        self.finish_zone_events(std::slice::from_ref(&event), &[]);
    }

    pub(super) fn blink_group_until_end_step(
        &mut self,
        item: &SpellView,
        under_owner: bool,
        tapped: bool,
        actual_exile_only: bool,
        counter: Option<(CounterKind, u64)>,
    ) {
        let ids: Vec<_> = item
            .targets
            .iter()
            .filter_map(|bound| {
                let Target::Card(id) = bound.target else {
                    return None;
                };
                (self.same_target_object(*bound) && self.on_battlefield(id)).then_some(id)
            })
            .collect();
        self.blink_battlefield_until_end_step(
            item,
            &ids,
            under_owner,
            tapped,
            actual_exile_only,
            counter,
        );
    }

    pub(super) fn blink_source_until_end_step(&mut self, item: &SpellView, tapped: bool) {
        if let Some(source) = item.source.filter(|source| {
            self.on_battlefield(source.id) && self.object_ref(source.id) == source.object
        }) {
            self.blink_battlefield_until_end_step(item, &[source.id], true, tapped, true, None);
        }
    }

    pub(super) fn blink_crew_contributors_until_end_step(&mut self, item: &SpellView) {
        let Some(source) = item.source else { return };
        let ids: Vec<_> = self
            .crew_contributors(source.object)
            .iter()
            .filter_map(|object| {
                (self.on_battlefield(object.card) && self.object_ref(object.card) == *object)
                    .then_some(object.card)
            })
            .collect();
        self.blink_battlefield_until_end_step(item, &ids, true, true, true, None);
    }

    fn blink_battlefield_until_end_step(
        &mut self,
        item: &SpellView,
        ids: &[CardId],
        under_owner: bool,
        tapped: bool,
        actual_exile_only: bool,
        counter: Option<(CounterKind, u64)>,
    ) {
        if ids.is_empty() {
            return;
        }
        // Freeze all recipients and their owners before ANY departure. Linked
        // returns may suspend entry choices only after the entire exile batch.
        let events = self.move_objects_raw(ids, Zone::Exile);
        let mut returning = events
            .iter()
            .filter(|event| {
                event.moved
                    && (event.destination == Zone::Exile
                        || (!actual_exile_only
                            && matches!(event.destination, Zone::Graveyard | Zone::Command)))
                    && event.was_card
            })
            .flat_map(|event| {
                event.objects_after().map(|object| ReturnCardView {
                    object,
                    zone: event.destination,
                    tapped,
                    controller: if under_owner {
                        event.before.owner
                    } else {
                        item.controller
                    },
                    counter,
                })
            });
        // These events can establish the delayed trigger even if its return
        // effect has no physical card to follow.
        let empty_return = || {
            let event = if counter.is_some() {
                events.first()
            } else if actual_exile_only {
                events.iter().find(|event| {
                    event.moved && event.destination == Zone::Exile && !event.was_card
                })
            } else {
                None
            }?;
            Some(ReturnCardView {
                object: event.after,
                zone: Zone::Exile,
                controller: event.before.owner,
                counter,
                tapped,
            })
        };
        if let Some(first) = returning.next().or_else(empty_return) {
            let companions: Vec<_> = returning.collect();
            self.register_delayed_return(
                item,
                ReturnLinkView {
                    private: false,
                    exile_after: false,
                    to_owner_hand: false,
                    object: first.object,
                    zone: first.zone,
                    controller: first.controller,
                    counter: first.counter,
                    tapped: first.tapped,
                    additional_returning: (!companions.is_empty()).then(|| Box::new(companions)),
                },
            );
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn blink_target_until_owners_end_step(&mut self, item: &SpellView) {
        let target = item.targets.iter().find_map(|bound| match bound.target {
            Target::Card(card) if self.same_target_object(*bound) && self.on_battlefield(card) => {
                Some(card)
            }
            _ => None,
        });
        let Some(card) = target else { return };

        let events = self.move_objects_raw(&[card], Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile {
                let owner = event.before.owner;
                let returning = ReturnLinkView::from_event(event, owner, None, false, false);
                self.register_delayed_return_at(item, returning, Some(owner));
            }
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn return_death_card(&mut self, item: &SpellView, kind: ReturnKind) {
        let Some(link) = &item.return_link else {
            return;
        };
        let Some(source) = item.source else {
            return;
        };
        let mut link = (**link).clone();
        let counter = match kind {
            ReturnKind::WithoutAbilities
            | ReturnKind::SkeletonWithoutAbilities
            | ReturnKind::AdditionalCreatureTypes(_)
            | ReturnKind::Characteristics(_)
            | ReturnKind::Treasure => None,
            ReturnKind::Revival => {
                let amount = link.counter.or_rollback("captured revival counters").1;
                assert!(amount > 0);
                link.set_recipient_values(
                    item.controller,
                    Some((CounterKind::Revival, amount - 1)),
                );
                self.register_delayed_return(item, link);
                return;
            }
            ReturnKind::Persist => Some((CounterKind::MinusOne, 1)),
            ReturnKind::HeroFinality => Some((CounterKind::Finality, 1)),
            ReturnKind::FlyingRobot => link.counter,
            ReturnKind::Demon => Some((CounterKind::PlusOne, 2)),
            ReturnKind::Angel => Some((CounterKind::PlusOne, 1)),
        };
        let controller = if kind == ReturnKind::Treasure {
            item.controller
        } else {
            link.controller
        };
        link.set_recipient_values(controller, counter);
        let modification = (kind != ReturnKind::Persist).then_some((kind, source.object));
        self.stage_linked_return(&link, modification);
    }

    pub(super) fn return_controller(
        &self,
        id: CardId,
        controller: Player,
        spec: ReturnSpec,
    ) -> Player {
        if spec.under_controller {
            controller
        } else {
            self.state.objects[id as usize].owner
        }
    }

    pub(super) fn return_entry_move(
        &self,
        id: CardId,
        controller: Player,
        spec: ReturnSpec,
    ) -> entries::EntryMove {
        let mut movement = self.entry_move(id, Zone::Battlefield, spec.tapped);
        movement.controller = self.return_controller(id, controller, spec);
        movement.effect_counter = spec.counter;
        movement
    }

    pub(super) fn return_event_card(&mut self, item: &SpellView, spec: ReturnSpec) {
        let Some(link) = &item.return_link else {
            return;
        };
        // A copy can have a different controller. Reuse the exact arrivals,
        // and apply this ability's entry instructions when it resolves.
        let moves = link
            .cards()
            .filter(|&card| self.can_follow_return(card))
            .map(|card| self.return_entry_move(card.object.card, item.controller, spec))
            .collect();
        self.stage_entries(moves, None);
    }

    pub(super) fn return_targets_as_skeletons(&mut self, item: &SpellView) {
        let source = item
            .source
            .or_rollback("targeted return has a source")
            .object;
        let moves = item
            .targets
            .iter()
            .filter(|&&target| self.same_target_object(target))
            .filter_map(|target| target.object)
            .map(|object| {
                let mut movement = self.entry_move(object.card, Zone::Battlefield, false);
                movement.controller = item.controller;
                movement.return_modification = Some((ReturnKind::SkeletonWithoutAbilities, source));
                movement
            })
            .collect();
        self.stage_entries(moves, None);
    }

    pub(super) fn can_observe_private_return(&self, viewer: Player, link: &ReturnLinkView) -> bool {
        link.cards().all(|card| {
            card.zone == Zone::Exile
                && self.can_follow_return(card)
                && self.exiled_face_down(card.object)
                && self.can_view_hideaway(viewer, card.object)
        })
    }

    fn can_follow_return(&self, card: ReturnCardView) -> bool {
        self.state
            .objects
            .get(card.object.card as usize)
            .is_some_and(|object| {
                object.generation == card.object.generation
                    && object.zone == card.zone
                    && !object.is_token()
            })
    }
    fn stage_linked_return(
        &mut self,
        link: &ReturnLinkView,
        modification: Option<(ReturnKind, ObjectRef)>,
    ) {
        let movements = link
            .cards()
            .filter(|&card| self.can_follow_return(card))
            .map(|card| {
                let tapped = card.tapped
                    || modification.is_some_and(|(kind, _)| kind == ReturnKind::Treasure);
                let mut movement = self.entry_move(card.object.card, Zone::Battlefield, tapped);
                movement.controller = card.controller;
                movement.effect_counter = card.counter;
                movement.return_modification = modification;
                movement
            })
            .collect();
        self.stage_entries(movements, None);
    }
    pub(super) fn queue_delayed_returns(&mut self) {
        let Some(rows) = self.state.delayed_returns.take() else {
            return;
        };
        let mut retained = Vec::new();
        for row in *rows {
            let end_step_player = row
                .view
                .end_step_player
                .or(row.view.own_end_step.then_some(row.view.controller));
            if end_step_player.is_some_and(|player| player != self.state.active) {
                retained.push(row);
                continue;
            }
            let mut item = row.item;
            item.id = self.next_stack_id();
            item.kind = StackKind::DelayedReturn;
            item.return_link = Some(Box::new(row.view.returning));
            item.targets.clear();
            item.target_type_slots = None;
            item.mode = None;
            self.state.pending_triggers.push(item);
        }
        if !retained.is_empty() {
            self.state.delayed_returns = Some(Box::new(retained.into()));
        }
    }
    pub(super) fn event_card_can_return_from_graveyard(&self, item: &SpellView) -> bool {
        item.return_link.as_ref().is_some_and(|link| {
            link.cards().any(|card| {
                card.zone == Zone::Graveyard
                    && self.can_follow_return(card)
                    && self.can_offer_permanent_entry(card.object.card, item.controller)
            })
        })
    }

    pub(super) fn resolve_delayed_return(&mut self, item: &SpellView) {
        let Some(link) = &item.return_link else {
            return;
        };
        if link.to_owner_hand {
            let object = link.object;
            // A spell copy that entered as a token can leave the battlefield.
            if self.on_battlefield(object.card) && self.object_ref(object.card) == object {
                let events = self.move_objects_raw(&[object.card], Zone::Hand);
                self.finish_zone_events(&events, &[]);
            }
        } else if link.exile_after {
            let ids: Vec<_> = link
                .cards()
                .filter(|&card| self.can_follow_return(card))
                .map(|card| card.object.card)
                .collect();
            let events = self.move_objects_raw(&ids, Zone::Exile);
            self.finish_zone_events(&events, &[]);
        } else {
            self.stage_linked_return(link, None);
        }
    }
    pub(super) fn apply_return_modification(
        &mut self,
        recipient: ObjectRef,
        kind: ReturnKind,
        source: ObjectRef,
    ) {
        if kind == ReturnKind::WithoutAbilities {
            self.remove_abilities_exact(
                &[recipient],
                source,
                self.state.objects[recipient.card as usize].controller,
                crate::cards::AnimationDuration::Permanent,
            );
            return;
        }
        if let ReturnKind::Characteristics(addition) = kind {
            self.add_characteristics_to(&[recipient], addition);
            return;
        }
        if kind == ReturnKind::FlyingRobot {
            let timestamp = self.next_role_timestamp();
            self.apply_resolved_animation(characteristic_layers::flying_robot_form(
                recipient, timestamp,
            ));
            return;
        }
        let Some((types, keywords)) = modification(kind) else {
            return;
        };
        let keywords = ability_evaluation::KeywordProhibitions::for_grant(self, keywords)
            .allowed(recipient.card, keywords);
        let timestamp = self.next_role_timestamp();
        let state = self.state.roles.as_mut().or_rollback("active roles");
        state
            .creature_types
            .push(subtypes::CreatureTypesEffectView {
                recipient,
                source,
                types,
                additional: true,
                until_cleanup: false,
                timestamp,
            });
        if keywords != Keywords::NONE {
            state.keyword_effects.push(KeywordEffectView {
                recipient,
                origin: KeywordEffectOrigin::Resolution { source },
                keywords,
                rules: Keywords::NONE,
                timestamp,
                expires_turn: None,
            });
        }
    }
    pub(super) fn return_links_bytes(&self) -> usize {
        self.state.delayed_returns.as_ref().map_or(0, |rows| {
            std::mem::size_of_val(&**rows)
                + rows
                    .iter()
                    .map(|row| {
                        std::mem::size_of::<DelayedReturn>()
                            + row.item.owned_bytes()
                            + row.view.returning.companions_bytes()
                    })
                    .sum::<usize>()
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PlayerDamageShieldView {
    #[serde(skip_serializing_if = "is_false")]
    pub protection_from_everything: bool,
    pub source: ObjectRef,
    pub source_card: Card,
    pub controller: Player,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_turn: Option<u32>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn player_protected_from_everything(&self, player: Player) -> bool {
        self.state.roles.as_ref().is_some_and(|roles| {
            roles
                .player_damage_shields
                .iter()
                .any(|shield| shield.controller == player && shield.protection_from_everything)
        })
    }
    pub(super) fn prevent_player_damage_until_next_turn(
        &mut self,
        item: &SpellView,
        protection_from_everything: bool,
    ) {
        self.prevent_player_damage(item, None, protection_from_everything);
    }
    pub(super) fn prevent_player_damage_this_turn(&mut self, item: &SpellView) {
        self.prevent_player_damage(item, Some(self.state.turn), false);
    }
    fn prevent_player_damage(
        &mut self,
        item: &SpellView,
        expires_turn: Option<u32>,
        protection_from_everything: bool,
    ) {
        let source = item.source.or_rollback("prevention source");
        self.state
            .roles
            .get_or_insert_default()
            .player_damage_shields
            .push(PlayerDamageShieldView {
                protection_from_everything,
                source: source.object,
                source_card: source.card,
                controller: item.controller,
                expires_turn,
            });
    }
}
