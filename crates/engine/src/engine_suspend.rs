//! Exile countdowns and suspend (CR 702.62) retain exact incarnations and use
//! ordinary stack triggers. Only suspend adds haste to the spell's result.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ExileCountdownView {
    pub object: ObjectRef,
    pub counter: CounterKind,
    pub generic_reduction: u32,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ExileLandfallReturnView {
    pub object: ObjectRef,
    pub counter: CounterKind,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SuspendState {
    cards: legality_work::Rows<ObjectRef>,
    countdowns: legality_work::Rows<ExileCountdownView>,
    landfall_returns: legality_work::Rows<ExileLandfallReturnView>,
    offering: Option<ObjectRef>,
    casting: Option<(u64, ObjectRef)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(state: &Option<Box<SuspendState>>) -> usize {
    state.as_ref().map_or(0, |state| {
        std::mem::size_of::<SuspendState>()
            + state.cards.len() * std::mem::size_of::<ObjectRef>()
            + state.countdowns.len() * std::mem::size_of::<ExileCountdownView>()
            + state.landfall_returns.len() * std::mem::size_of::<ExileLandfallReturnView>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn release_suspend(&mut self) {
        if self.state.suspend.as_ref().is_some_and(|state| {
            state.cards.is_empty()
                && state.countdowns.is_empty()
                && state.landfall_returns.is_empty()
                && state.offering.is_none()
                && state.casting.is_none()
        }) {
            self.state.suspend = None;
        }
    }
    fn has_suspend(&self, object: ObjectRef) -> bool {
        self.is_exact_face_up_exile_card(object)
            && (self.state.objects[object.card as usize]
                .card
                .suspend_cost()
                .is_some()
                || self
                    .state
                    .suspend
                    .as_ref()
                    .is_some_and(|state| state.cards.contains(&object)))
    }
    pub(super) fn suspend_views(&self) -> Option<Vec<ObjectRef>> {
        if self.state.suspend.is_none() && self.state.named_counters.is_none() {
            return None;
        }
        // Keep grant order first, then independent printed cards in counter
        // order. Share the face-down exile index across both passes.
        ability_evaluation::during_visit(self, || {
            let mut cards = Vec::new();
            let mut seen = linear::IdSet::default();
            if let Some(state) = &self.state.suspend {
                for &object in &state.cards {
                    if self.is_exact_face_up_exile_card(object)
                        && seen.insert(linear::identity(Some(object)))
                    {
                        cards.push(object);
                    }
                }
            }
            if let Some(rows) = &self.state.named_counters {
                for row in rows.iter() {
                    let object = row.object();
                    if row.count(CounterKind::Time) != 0
                        && self.is_exact_face_up_exile_card(object)
                        && self.state.objects[object.card as usize]
                            .card
                            .suspend_cost()
                            .is_some()
                        && seen.insert(linear::identity(Some(object)))
                    {
                        cards.push(object);
                    }
                }
            }
            (!cards.is_empty()).then_some(cards)
        })
    }
    pub(super) fn forget_suspend_card(&mut self, object: ObjectRef) {
        if let Some(state) = &mut self.state.suspend {
            state.cards.retain(|&r| r != object);
            state.countdowns.retain(|grant| grant.object != object);
            state
                .landfall_returns
                .retain(|grant| grant.object != object);
        }
        self.release_suspend();
    }
    pub(super) fn suspend_captured_spell(&mut self, item: &SpellView, time: u16) {
        let Some(event) = &item.copy_event else {
            return;
        };
        let Some(source) = event.spell.source else {
            return;
        };
        // A captured departed spell remains copyable, but its new graveyard or
        // exile incarnation is never rebound by the later exile instruction.
        if !self.state.stack.iter().any(|spell| {
            spell.kind == StackKind::Spell
                && spell.id == event.spell.id
                && spell.source.is_some_and(|s| s.object == source.object)
        }) || self.object_ref(source.id) != source.object
            || self.state.objects[source.id as usize].zone != Zone::Stack
        {
            return;
        }
        self.exile_with_suspend(source.id, time, replacements::ResumeMode::Program);
    }
    pub(super) fn exile_with_suspend(
        &mut self,
        card: CardId,
        time: u16,
        mode: replacements::ResumeMode,
    ) {
        let physical = self.state.objects[card as usize].is_card();
        let moved = self.move_object(card, Zone::Exile);
        if !physical || !moved.moved || moved.destination != Zone::Exile {
            return;
        }
        let state = self.state.suspend.get_or_insert_with(Default::default);
        if !state.cards.contains(&moved.after) {
            state.cards.push(moved.after);
        }
        self.effect_counter(card, CounterKind::Time, u64::from(time), mode);
    }
    fn queue_suspend_trigger(&mut self, object: ObjectRef, kind: StackKind) {
        let owner = self.state.objects[object.card as usize].owner;
        let mut item = self.activation_item(owner, object.card, 0);
        item.kind = kind;
        item.attachment_trigger = None;
        item.source_counter_lki = None;
        item.source_quantity_lki = None;
        self.state.pending_triggers.push(item);
    }
    pub(super) fn queue_suspend_upkeep(&mut self) {
        for object in self.suspend_views().into_iter().flatten() {
            if self.state.objects[object.card as usize].owner == self.state.active
                && self.counter_count(object.card, CounterKind::Time) > 0
            {
                self.queue_suspend_trigger(object, StackKind::SuspendTick);
            }
        }
        let grants = self
            .state
            .suspend
            .as_ref()
            .map(|state| state.countdowns.clone());
        for grant in grants.into_iter().flatten() {
            if self.state.objects[grant.object.card as usize].owner == self.state.active {
                self.queue_suspend_trigger(
                    grant.object,
                    StackKind::ExileCounterTick {
                        counter: grant.counter,
                    },
                );
            }
        }
    }
    pub(super) fn queue_countered_exile_upkeep(&mut self) {
        let active = self.state.active;
        let ready: Vec<_> = self
            .state
            .named_counters
            .iter()
            .flat_map(|rows| rows.iter())
            .flat_map(|row| {
                let reference = row.object();
                let card = &self.state.objects[reference.card as usize];
                (card.owner == active && self.is_exact_face_up_exile_card(reference))
                    .then(|| card.card.triggers().iter().enumerate())
                    .into_iter()
                    .flatten()
                    .filter_map(move |(ability, trigger)| match trigger.condition.event() {
                        TriggerCondition::ExiledWithCounterAtOwnersUpkeep(kind)
                            if row.count(kind) != 0 =>
                        {
                            Some((reference.card, ability))
                        }
                        _ => None,
                    })
            })
            .collect();
        for (card, ability) in ready {
            self.queue_trigger(&self.object_view(card), ability);
        }
    }

    pub(super) fn remove_exile_source_counter_then_return(
        &mut self,
        item: &SpellView,
        counter: CounterKind,
    ) {
        let Some(source) = item
            .source
            .filter(|source| self.is_exact_face_up_exile_card(source.object))
        else {
            return;
        };
        let count = self.counter_count(source.id, counter);
        if count == 0 {
            return;
        }
        self.pay_counters(source.id, &Counters::of(counter, 1));
        if count == 1 && self.is_exact_face_up_exile_card(source.object) {
            let mut movement = self.entry_move(source.id, Zone::Battlefield, false);
            movement.controller = movement.before.owner;
            self.stage_entries(vec![movement], None);
        }
    }

    pub(super) fn exile_countdown_views(&self) -> Option<Vec<ExileCountdownView>> {
        let grants = &self.state.suspend.as_ref()?.countdowns;
        (!grants.is_empty()).then(|| grants.to_vec())
    }
    pub(super) fn exile_landfall_return_views(&self) -> Option<Vec<ExileLandfallReturnView>> {
        let grants = &self.state.suspend.as_ref()?.landfall_returns;
        (!grants.is_empty()).then(|| grants.to_vec())
    }

    pub(super) fn exile_source_with_landfall_return(
        &mut self,
        item: &SpellView,
        counter: CounterKind,
    ) {
        let Some(source) = item.source else { return };
        if !self.on_battlefield(source.id) || self.object_ref(source.id) != source.object {
            return;
        }
        let event = self.move_object(source.id, Zone::Exile);
        if event.moved && event.destination == Zone::Exile && event.was_card {
            for object in event.objects_after() {
                self.state
                    .suspend
                    .get_or_insert_default()
                    .landfall_returns
                    .push(ExileLandfallReturnView { object, counter });
            }
        }
    }

    pub(super) fn queue_exile_landfall_returns(&mut self, entrant: &ObjectView) {
        if entrant.kinds & 2 == 0 {
            return;
        }
        let Some(state) = &self.state.suspend else {
            return;
        };
        let grants: Vec<_> = state
            .landfall_returns
            .iter()
            .copied()
            .filter(|grant| {
                self.state.objects[grant.object.card as usize].owner == entrant.controller
            })
            .collect();
        for grant in grants {
            self.queue_suspend_trigger(
                grant.object,
                StackKind::ExileLandfallReturn {
                    counter: grant.counter,
                },
            );
            self.state.pending_trigger_mut().entering_object = Some(entrant.reference);
        }
    }

    pub(super) fn offer_exile_landfall_counter(&mut self, item: &SpellView) -> bool {
        let live = item
            .source
            .is_some_and(|source| self.is_exact_face_up_exile_card(source.object));
        let resolution = self.state.active_resolution_mut();
        if !live {
            resolution.pc = resolution.program.len();
            return false;
        }
        self.state.pending = Pending::EffectOptional {
            player: item.controller,
            skip_to: resolution.pc + 2,
        };
        true
    }

    pub(super) fn apply_exile_landfall_counter(&mut self, item: &SpellView, return_source: bool) {
        let StackKind::ExileLandfallReturn { counter } = item.kind else {
            return;
        };
        let Some(source) = item
            .source
            .filter(|source| self.is_exact_face_up_exile_card(source.object))
        else {
            return;
        };
        if return_source {
            let count = self.counter_count(source.id, counter);
            self.state.active_resolution_mut().moved_count = Some(count);
            let mut entry = self.entry_move(source.id, Zone::Battlefield, false);
            entry.controller = self.state.objects[source.id as usize].owner;
            entry.effect_counter = Some((CounterKind::PlusOne, count));
            self.stage_entries(vec![entry], None);
        } else {
            self.effect_counter(source.id, counter, 1, replacements::ResumeMode::Program);
        }
    }
    pub(super) fn grant_exile_countdown(
        &mut self,
        object: ObjectRef,
        counter: CounterKind,
        amount: u16,
        generic_reduction: u32,
    ) {
        self.state
            .suspend
            .get_or_insert_with(Default::default)
            .countdowns
            .push(ExileCountdownView {
                object,
                counter,
                generic_reduction,
            });
        self.effect_counter(
            object.card,
            counter,
            u64::from(amount),
            replacements::ResumeMode::Program,
        );
    }
    pub(super) fn exile_countdowns_reaching_zero(
        &self,
        object: ObjectRef,
        after: &Counters,
    ) -> Vec<ExileCountdownView> {
        let Some(state) = &self.state.suspend else {
            return Vec::new();
        };
        state
            .countdowns
            .iter()
            .copied()
            .filter(|grant| {
                grant.object == object
                    && after.get(grant.counter) == 0
                    && self.counter_count(object.card, grant.counter) != 0
            })
            .collect()
    }
    pub(super) fn queue_exile_counter_cast(&mut self, grant: ExileCountdownView) {
        self.queue_suspend_trigger(
            grant.object,
            StackKind::ExileCounterCast {
                generic_reduction: grant.generic_reduction,
            },
        );
    }
    fn is_same_exiled_card(&self, object: ObjectRef) -> bool {
        self.object_ref(object.card) == object
            && self.state.objects[object.card as usize].zone == Zone::Exile
    }
    pub(super) fn resolve_exile_counter_tick(&mut self, item: &SpellView) {
        let StackKind::ExileCounterTick { counter } = item.kind else {
            return;
        };
        let Some(source) = item.source else { return };
        if self.is_same_exiled_card(source.object) && self.counter_count(source.id, counter) != 0 {
            self.pay_counters(source.id, &Counters::of(counter, 1));
        }
    }
    pub(super) fn resolve_exile_counter_cast(&mut self, item: &SpellView) -> bool {
        let StackKind::ExileCounterCast { generic_reduction } = item.kind else {
            return false;
        };
        let Some(source) = item.source else {
            return false;
        };
        if !self.is_same_exiled_card(source.object) {
            return false;
        }
        self.offer_cards_with_paid_rules(
            item.controller,
            Zone::Exile,
            vec![source.object],
            Some(1),
            ResolutionPaidCast {
                kinds: u8::MAX,
                generic_reduction,
                exile_instants_sorceries: false,
                bottom_on_graveyard: false,
                spend_any_mana: false,
            },
        );
        true
    }
    pub(super) fn queue_suspend_cast(&mut self, object: ObjectRef) {
        if self.has_suspend(object) {
            self.queue_suspend_trigger(object, StackKind::SuspendCast);
        }
    }
    pub(super) fn resolve_suspend_tick(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        // The upkeep's intervening-if checks suspension again on resolution.
        if self.has_suspend(source.object) && self.counter_count(source.id, CounterKind::Time) > 0 {
            self.pay_counters(source.id, &Counters::of(CounterKind::Time, 1));
        }
    }
    pub(super) fn resolve_suspend_cast(&mut self, item: &SpellView) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        // The last-counter trigger only checks that the exact card is still
        // exiled; adding another time counter does not invalidate that trigger.
        if !self.has_suspend(source.object) {
            return false;
        }
        self.state.suspend.get_or_insert_default().offering = Some(source.object);
        self.state.resolution_free_casts = Some(Box::new(ResolutionFreeCasts {
            additional_origin: None,
            include_owned_viewable_exile: false,
            discard_instead_of_mana: false,
            permanent_type: None,
            permanent_spell_only: false,
            uncast_to_hand: false,
            siege_transformed: false,
            spell_kinds: 0,
            paid: None,
            casts_remaining: Some(1),
            pending_cast: None,
            remaining_mana_value: None,
            alternative_cost: None,
            maximum_mana_value: None,
            origin: Zone::Exile,
            exile_on_graveyard: false,
            allow_lands: true,
            player: item.controller,
            remaining: vec![source.object],
        }));
        self.state.pending = Pending::ResolutionCasts {
            player: item.controller,
        };
        true
    }
    pub(super) fn remember_suspend_cast(&mut self, object: ObjectRef, stack: u64) {
        let current = self.object_ref(object.card);
        if let Some(state) = &mut self.state.suspend
            && state.offering == Some(object)
        {
            state.casting = Some((stack, current));
        }
    }
    pub(super) fn commit_suspend_cast(&mut self, stack: Option<usize>) {
        let Some(index) = stack else {
            return;
        };
        let item = &self.state.stack[index];
        let Some(source) = item.source else {
            return;
        };
        if !self
            .state
            .suspend
            .as_ref()
            .is_some_and(|state| state.casting == Some((item.id, source.object)))
        {
            return;
        }
        let controller = item.controller;
        let creature = source.card.kind_mask() & 1 != 0;
        let object = source.object;
        self.state.suspend.as_mut().or_rollback("suspend").casting = None;
        if creature {
            let timestamp = self.next_role_timestamp();
            self.state
                .roles
                .as_mut()
                .or_rollback("active roles")
                .keyword_effects
                .push(KeywordEffectView {
                    recipient: object,
                    origin: KeywordEffectOrigin::SuspendHaste { controller },
                    keywords: Keywords::HASTE,
                    rules: Keywords::NONE,
                    timestamp,
                    expires_turn: None,
                });
        }
    }
    pub(super) fn finish_suspend_offer(&mut self) {
        if let Some(state) = &mut self.state.suspend {
            state.offering = None;
            state.casting = None;
        }
        self.release_suspend();
    }
    pub(super) fn end_suspend_haste(&mut self, object: ObjectRef) {
        if let Some(state) = &mut self.state.roles {
            state.keyword_effects.retain(|row| {
                row.recipient != object
                    || !matches!(row.origin, KeywordEffectOrigin::SuspendHaste { .. })
            });
        }
    }
}
