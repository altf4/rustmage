//! Untap prohibitions are external continuous rules, distinct from abilities on
//! the affected permanent. Prohibitions apply before stun replacements.
use super::*;
use crate::cards::{StaticAbilityFragment, UntapRestriction};
use ability_world::CharacteristicWorld;
use characteristic_query::CharacteristicQuery;

#[cfg(feature = "test-support")]
thread_local! {
    static UNTAP_ATTACHMENT_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[inline]
fn untap_attachment_row() {
    #[cfg(feature = "test-support")]
    UNTAP_ATTACHMENT_ROWS.set(UNTAP_ATTACHMENT_ROWS.get() + 1);
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_untap_attachment_rows() -> usize {
        UNTAP_ATTACHMENT_ROWS.replace(0)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) enum UntapCause {
    Effect,
    ControllerStep(Player),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct UntapStepChoice {
    pub(super) remaining: legality_work::Rows<ObjectRef>,
    declined: legality_work::Rows<ObjectRef>,
    limit: Option<u16>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct UntapStepSelection {
    pub(super) candidates: legality_work::Rows<ObjectRef>,
    pub(super) selected: legality_work::Rows<ObjectRef>,
    limit: u16,
}

impl UntapStepSelection {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + (self.candidates.len() + self.selected.len()) * std::mem::size_of::<ObjectRef>()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl UntapStepChoice {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + (self.remaining.len() + self.declined.len()) * std::mem::size_of::<ObjectRef>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn prevent_kinds_untap_in_target_players_next_step(
        &mut self,
        item: &SpellView,
        kinds: u16,
    ) {
        for bound in &item.targets {
            if let Target::Player(player) = bound.target {
                self.prevent_kinds_untap_in_next_step(player, kinds);
            }
        }
    }

    pub(super) fn prevent_kinds_untap_in_next_step(&mut self, player: Player, kinds: u16) {
        self.state
            .roles
            .get_or_insert_with(Default::default)
            .next_untap_kind_locks[player.index()] |= kinds;
    }

    pub(super) fn prevent_untap_in_your_next_step(&mut self, item: &SpellView, subject: Subject) {
        let recipients: Vec<_> = self
            .permanent_subjects(item, subject)
            .into_iter()
            .filter(|&id| self.on_battlefield(id))
            .map(|id| self.object_ref(id))
            .collect();
        if recipients.is_empty() {
            return;
        }
        let slots = &mut self
            .state
            .roles
            .get_or_insert_with(Default::default)
            .next_players_untap_locks[item.controller.index()];
        for recipient in recipients {
            let index = recipient.card as usize;
            if slots.len() <= index {
                slots.resize(index + 1, None);
            }
            slots[index] = Some(recipient);
        }
    }
    pub(super) fn prevent_next_controller_untap(&mut self, item: &SpellView, subject: Subject) {
        self.prevent_next_controller_untaps(self.permanent_subjects(item, subject));
    }

    pub(super) fn prevent_next_controller_untaps(&mut self, recipients: Vec<CardId>) {
        if recipients.len() <= 1 {
            self.prevent_controller_untap_steps(recipients, 1);
            return;
        }
        // Inserting an unordered group into the sorted table one at a time
        // shifts the entire table per recipient. Existing multi-step locks
        // retain every copy while a new one-step effect adds at most one.
        let mut covered = self
            .state
            .roles
            .as_ref()
            .map_or_else(linear::IdSet::default, |roles| {
                linear::IdSet::objects(&roles.next_controller_untap_locks)
            });
        let additions: Vec<_> = recipients
            .into_iter()
            .filter(|&id| self.on_battlefield(id))
            .map(|id| self.object_ref(id))
            .filter(|&object| covered.insert(linear::identity(Some(object))))
            .collect();
        if !additions.is_empty() {
            let locks = &mut self
                .state
                .roles
                .get_or_insert_default()
                .next_controller_untap_locks;
            locks
                .try_reserve(additions.len())
                .capacity("untap restriction capacity exhausted");
            locks.extend(additions);
            linear::order(locks, |&object| linear::identity(Some(object)));
        }
    }

    pub(super) fn prevent_controller_untap_steps(&mut self, recipients: Vec<CardId>, steps: u8) {
        for id in recipients {
            if !self.on_battlefield(id) {
                continue;
            }
            let recipient = self.object_ref(id);
            let locks = &mut self
                .state
                .roles
                .get_or_insert_with(Default::default)
                .next_controller_untap_locks;
            // An additional effect covers only the steps beyond an existing lock.
            let start = locks.partition_point(|&r| r < recipient);
            let present = locks[start..]
                .iter()
                .take_while(|&&r| r == recipient)
                .count();
            for _ in present..usize::from(steps) {
                locks
                    .try_reserve(1)
                    .capacity("untap restriction capacity exhausted");
                locks.insert(start, recipient);
            }
        }
    }

    pub(super) fn tap_permanents_and_prevent_players_next_untap(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        kinds: u16,
    ) {
        let seats = self
            .program_players(players, item)
            .fold([false; 2], |mut seats, player| {
                seats[player.index()] = true;
                seats
            });
        let query = self.characteristic_query();
        let recipients: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let seat = object.controller.index();
                let id = id as CardId;
                (object.zone == Zone::Battlefield && seats[seat] && query.kinds(id) & kinds != 0)
                    .then(|| (seat, self.object_ref(id)))
            })
            .collect();
        if recipients.is_empty() {
            return;
        }
        let roles = self.state.roles.get_or_insert_with(Default::default);
        for &(seat, recipient) in &recipients {
            let slots = &mut roles.next_players_untap_locks[seat];
            let index = recipient.card as usize;
            if slots.len() <= index {
                slots.resize(index + 1, None);
            }
            slots[index] = Some(recipient);
        }
        let ids: Vec<_> = recipients
            .into_iter()
            .map(|(_, object)| object.card)
            .collect();
        self.tap_objects_as(item.controller, &ids);
    }

    pub(super) fn forget_next_untap_locks(&mut self, recipient: ObjectRef) {
        let Some(roles) = &mut self.state.roles else {
            return;
        };
        while let Ok(index) = roles.next_controller_untap_locks.binary_search(&recipient) {
            roles.next_controller_untap_locks.remove(index);
        }
        for locks in &mut roles.next_players_untap_locks {
            if let Some(slot) = locks.get_mut(recipient.card as usize)
                && *slot == Some(recipient)
            {
                *slot = None;
            }
        }
    }

    fn expire_next_controller_untap_locks(&mut self, player: Player) {
        if let Some(roles) = &mut self.state.roles {
            let mut last = None;
            roles.next_controller_untap_locks.retain(|recipient| {
                let object = &self.state.objects[recipient.card as usize];
                let repeated = last.replace(*recipient) == Some(*recipient);
                object.generation == recipient.generation
                    && (object.controller != player || repeated)
            });
        }
    }

    fn has_untap_rules(&self) -> bool {
        if self.state.exertions.is_some() || self.has_waiting_tap_duration() {
            return true;
        }
        if self.state.roles.as_ref().is_some_and(|state| {
            !state.next_controller_untap_locks.is_empty()
                || state
                    .next_players_untap_locks
                    .iter()
                    .any(|locks| !locks.is_empty())
                || state.next_untap_kind_locks != [0; 2]
                || state.source_linked_effects.iter().any(|row| {
                    matches!(
                        row.kind,
                        SourceLinkedEffectKind::PreventActivationsUntilUntapped
                            | SourceLinkedEffectKind::PreventUntap
                            | SourceLinkedEffectKind::PreventControllerUntapWhileSourceControlled
                    ) || row.kind.while_source_tapped()
                })
                || state
                    .animations
                    .iter()
                    .any(|row| row.while_source_tapped.is_some())
        }) {
            return true;
        }
        if self.state.step_sources.iter().any(|&id| {
            self.on_battlefield(id)
                && self.has_trigger(id, |ability| {
                    ability.condition.event() == TriggerCondition::SelfBecomesUntapped
                })
        }) || self.state.attachment_sources.iter().any(|&id| {
            self.has_trigger(id, |a| {
                a.condition.event() == TriggerCondition::AttachedBecomesUntapped
            })
        }) {
            return true;
        }
        self.state
            .static_sources
            .iter()
            .chain(&self.state.attachment_sources)
            .any(|&id| {
                self.state.objects[id as usize]
                    .card
                    .static_fragments()
                    .any(|fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::AttachedUntap(_)
                                | StaticAbilityFragment::SelfUntap(_)
                        )
                    })
            })
    }
    pub(super) fn untap_allowed(&self, id: CardId, cause: UntapCause) -> bool {
        let recipient = self.object_ref(id);
        if let UntapCause::ControllerStep(player) = cause
            && self.state.exertions.as_ref().is_some_and(|rows| {
                rows.iter()
                    .any(|row| row.object == recipient && row.player == player)
            })
        {
            return false;
        }
        Self::continuous_untap_allowed(self, id, cause)
    }
    pub(super) fn continuous_untap_allowed<W: CharacteristicWorld + ?Sized>(
        world: &W,
        id: CardId,
        cause: UntapCause,
    ) -> bool {
        let recipient = world.reference(id);
        if world.roles().is_some_and(|state| {
            (matches!(cause, UntapCause::ControllerStep(player) if player == world.object(id).controller)
                && state.next_controller_untap_locks.binary_search(&recipient).is_ok())
                || matches!(cause, UntapCause::ControllerStep(player)
                    if state.next_players_untap_locks[player.index()].get(id as usize)
                        == Some(&Some(recipient)))
                || Self::untap_kind_locked(world, id, cause)
                || state.source_linked_effects.iter().any(|row| {
                    row.recipient == recipient && Self::linked_untap_prohibited(world, row, cause)
                })
        }) {
            return false;
        }
        let query = CharacteristicQuery::in_world(world);
        !Self::printed_untap_prohibited(world, &query, recipient, recipient, cause, false)
            && !world.attachment_sources().iter().any(|&source| {
                untap_attachment_row();
                let object = world.object(source);
                object.zone == Zone::Battlefield
                    && object.attached_to == Some(recipient)
                    && Self::printed_untap_prohibited(
                        world,
                        &query,
                        world.reference(source),
                        recipient,
                        cause,
                        true,
                    )
            })
    }

    fn untap_kind_locked<W: CharacteristicWorld + ?Sized>(
        world: &W,
        id: CardId,
        cause: UntapCause,
    ) -> bool {
        matches!(cause, UntapCause::ControllerStep(player)
        if world.object(id).controller == player
        && world.roles().is_some_and(|roles| {
            let kinds = roles.next_untap_kind_locks[player.index()];
            kinds != 0 && world.kinds(id) & kinds != 0
        }))
    }

    fn linked_untap_prohibited<W: CharacteristicWorld + ?Sized>(
        world: &W,
        row: &source_linked_effects::SourceLinkedEffectView,
        cause: UntapCause,
    ) -> bool {
        let prohibits = match row.kind {
            SourceLinkedEffectKind::PreventUntap => true,
            SourceLinkedEffectKind::PreventControllerUntapWhileSourceTapped
            | SourceLinkedEffectKind::PreventControllerUntapWhileSourceControlled => {
                matches!(cause, UntapCause::ControllerStep(player)
                    if player == world.object(row.recipient.card).controller)
            }
            _ => false,
        };
        prohibits && source_linked_effects::active(world, row)
    }

    fn printed_untap_prohibited<W: CharacteristicWorld + ?Sized>(
        world: &W,
        query: &CharacteristicQuery<'_, W>,
        source: ObjectRef,
        recipient: ObjectRef,
        cause: UntapCause,
        attached: bool,
    ) -> bool {
        let provider = world.object(source.card);
        let controller_step = matches!(cause, UntapCause::ControllerStep(player)
            if player == world.object(recipient.card).controller);
        let holds = |value| {
            world
                .game()
                .stat_value_in_world(world, value, source, provider.controller)
                != 0
        };
        provider
            .card
            .static_ability_groups()
            .iter()
            .enumerate()
            .any(|(index, group)| {
                group.fragments.iter().any(|fragment| {
                    let restriction = match *fragment {
                        StaticAbilityFragment::SelfUntap(rule) if !attached => rule,
                        StaticAbilityFragment::AttachedUntap(rule) if attached => rule,
                        _ => return false,
                    };
                    query.continuous_group_available(source, index, group)
                        && (restriction == UntapRestriction::All
                            || (controller_step
                                && match restriction {
                                    UntapRestriction::ControllerStepUnless(value) => !holds(value),
                                    UntapRestriction::ControllerStepIf(value) => holds(value),
                                    UntapRestriction::ControllerStep | UntapRestriction::All => {
                                        true
                                    }
                                }))
                })
            })
    }

    fn untap_step_blocked_objects(
        &self,
        query: &CharacteristicQuery<'_, Self>,
        player: Player,
        recipients: Option<&linear::IdSet>,
    ) -> linear::IdSet {
        let mut blocked = linear::IdSet::default();
        let cause = UntapCause::ControllerStep(player);
        if let Some(exertions) = &self.state.exertions {
            for row in exertions.iter().filter(|row| row.player == player) {
                blocked.insert(linear::identity(Some(row.object)));
            }
        }
        if let Some(roles) = &self.state.roles {
            for &recipient in &roles.next_controller_untap_locks {
                if self.state.objects[recipient.card as usize].controller == player {
                    blocked.insert(linear::identity(Some(recipient)));
                }
            }
            for &recipient in roles.next_players_untap_locks[player.index()]
                .iter()
                .flatten()
            {
                blocked.insert(linear::identity(Some(recipient)));
            }
            for row in &roles.source_linked_effects {
                if Self::linked_untap_prohibited(self, row, cause) {
                    blocked.insert(linear::identity(Some(row.recipient)));
                }
            }
        }
        for &source in &self.state.attachment_sources {
            untap_attachment_row();
            let object = &self.state.objects[source as usize];
            if object.zone == Zone::Battlefield
                && let Some(recipient) = object.attached_to
                && self.object_ref(recipient.card) == recipient
                && self.on_battlefield(recipient.card)
                && recipients.map_or_else(
                    || self.state.objects[recipient.card as usize].controller == player,
                    |recipients| recipients.contains(recipient.card),
                )
                && !blocked.contains(linear::identity(Some(recipient)))
                && Self::printed_untap_prohibited(
                    self,
                    query,
                    self.object_ref(source),
                    recipient,
                    cause,
                    true,
                )
            {
                blocked.insert(linear::identity(Some(recipient)));
            }
        }
        blocked
    }

    fn step_untap_allowed(
        &self,
        query: &CharacteristicQuery<'_, Self>,
        blocked: &linear::IdSet,
        recipient: ObjectRef,
        cause: UntapCause,
    ) -> bool {
        !blocked.contains(linear::identity(Some(recipient)))
            && !Self::untap_kind_locked(self, recipient.card, cause)
            && !Self::printed_untap_prohibited(self, query, recipient, recipient, cause, false)
    }

    /// Return actual untaps controlled by the player taking this untap step.
    /// Effect untaps never contribute to this step receipt.
    pub(super) fn untap_objects(&mut self, ids: &[CardId], cause: UntapCause) -> u64 {
        let step_player = match cause {
            UntapCause::Effect => None,
            UntapCause::ControllerStep(player) => Some(player),
        };
        if !self.has_untap_rules() {
            let mut count = 0;
            for &id in ids {
                if self.on_battlefield(id) {
                    let object = &mut self.state.objects[id as usize];
                    if object.untap() && Some(object.controller) == step_player {
                        count += 1;
                    }
                }
            }
            return count;
        }
        // Decide the entire group before removing any stun counter. Untaps
        // caused by the turn-based action or one effect occur simultaneously.
        let allowed: Vec<_> = match cause {
            UntapCause::Effect => ids
                .iter()
                .copied()
                .filter(|&id| self.on_battlefield(id) && self.untap_allowed(id, cause))
                .collect(),
            UntapCause::ControllerStep(player) => {
                let query = self.characteristic_query();
                let recipients = linear::card_ids(ids);
                let blocked = self.untap_step_blocked_objects(&query, player, Some(&recipients));
                ids.iter()
                    .copied()
                    .filter(|&id| {
                        self.on_battlefield(id)
                            && self.step_untap_allowed(&query, &blocked, self.object_ref(id), cause)
                    })
                    .collect()
            }
        };
        let mut count = 0;
        let mut untapped = Vec::new();
        for id in allowed {
            let object = &mut self.state.objects[id as usize];
            if object.untap() {
                if Some(object.controller) == step_player {
                    count += 1;
                }
                untapped.push(self.object_ref(id));
            }
        }
        if !untapped.is_empty() {
            self.end_waiting_tap_durations(&untapped);
            self.forget_untapped_source_effects(&untapped);
            self.attached_untap_triggers(&untapped);
            self.self_untap_triggers(&untapped);
        }
        count
    }

    fn self_untap_triggers(&mut self, untapped: &[ObjectRef]) {
        if self
            .state
            .cast_rollback
            .as_ref()
            .is_some_and(|rollback| rollback.replay.is_some())
        {
            return;
        }
        for &object in untapped {
            if !self.state.step_sources.contains(&object.card)
                || !self.on_battlefield(object.card)
                || self.object_ref(object.card) != object
            {
                continue;
            }
            let source = self.object_view(object.card);
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::SelfBecomesUntapped {
                    self.queue_trigger(&source, index);
                }
            }
        }
    }

    /// Return true when the turn-based action pauses for an optional decision.
    pub(super) fn untap_active_player(&mut self) -> bool {
        let active = self.state.active;
        let may_skip = |fragment: &StaticAbilityFragment| {
            matches!(fragment, StaticAbilityFragment::MaySkipOwnUntap)
        };
        let mut remaining = Vec::new();
        let mut limit: Option<u16> = None;
        let query = std::cell::OnceCell::new();
        for &id in self.state.static_sources.iter().rev() {
            let object = &self.state.objects[id as usize];
            if object.controller == active {
                if object.zone == Zone::Battlefield
                    && object.tapped
                    && object.card.static_fragments().any(may_skip)
                    && query
                        .get_or_init(|| self.characteristic_query())
                        .continuous_fragment_available(id, may_skip)
                {
                    remaining.push(self.object_ref(id));
                }
            } else if object.zone == Zone::Battlefield
                || object.zone == Zone::Command && object.card.is_emblem()
            {
                for (index, group) in object.card.static_ability_groups().iter().enumerate() {
                    for fragment in group.fragments {
                        if let StaticAbilityFragment::OpponentUntapStepLimit(cap) = *fragment
                            && limit.is_none_or(|previous| cap < previous)
                            && query
                                .get_or_init(|| self.characteristic_query())
                                .continuous_group_available(self.object_ref(id), index, group)
                        {
                            limit = Some(cap);
                        }
                    }
                }
            }
        }
        if !remaining.is_empty() {
            let query = query.get_or_init(|| self.characteristic_query());
            let cause = UntapCause::ControllerStep(active);
            let blocked = self.untap_step_blocked_objects(query, active, None);
            remaining
                .retain(|&recipient| self.step_untap_allowed(query, &blocked, recipient, cause));
        }
        drop(query);
        if remaining.is_empty() {
            return self.start_untap_step_selection(&[], limit);
        }
        self.state.pending = Pending::UntapStepChoice(Box::new(UntapStepChoice {
            remaining: remaining.into(),
            declined: Default::default(),
            limit,
        }));
        true
    }

    pub(super) fn choose_untap_step(&mut self, untap: bool) {
        let pending = std::mem::replace(&mut self.state.pending, Pending::Priority);
        let Pending::UntapStepChoice(mut choice) = pending else {
            unreachable!("untap step choice");
        };
        let object = choice
            .remaining
            .pop()
            .or_rollback("one optional untap decision");
        if !untap {
            choice.declined.push(object);
        }
        if choice.remaining.is_empty() {
            if !self.start_untap_step_selection(&choice.declined, choice.limit) {
                self.begin_step(Step::Upkeep);
                self.give_priority();
            }
        } else {
            self.state.pending = Pending::UntapStepChoice(choice);
        }
    }

    fn start_untap_step_selection(&mut self, declined: &[ObjectRef], limit: Option<u16>) -> bool {
        if let Some(limit) = limit {
            if limit == 0 {
                self.commit_active_player_untaps(Some(&[]), &[]);
                return false;
            }
            let active = self.state.active;
            let query = self.characteristic_query();
            let mut blocked = self.untap_step_blocked_objects(&query, active, None);
            for &recipient in declined {
                blocked.insert(linear::identity(Some(recipient)));
            }
            let cause = UntapCause::ControllerStep(active);
            // Determine what would untap before applying any replacements. An
            // untap replaced by removing a stun counter still uses a selection.
            let candidates: Vec<_> = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(id, object)| {
                    let id = id as CardId;
                    let reference = self.object_ref(id);
                    (object.zone == Zone::Battlefield
                        && object.controller == active
                        && object.tapped
                        && self.step_untap_allowed(&query, &blocked, reference, cause))
                    .then_some(reference)
                })
                .collect();
            drop(query);
            if candidates.len() > usize::from(limit) {
                self.state.pending = Pending::UntapStepSelection(Box::new(UntapStepSelection {
                    candidates: candidates.into(),
                    selected: Default::default(),
                    limit,
                }));
                return true;
            }
            self.commit_active_player_untaps(Some(&candidates), &[]);
        } else {
            self.commit_active_player_untaps(None, declined);
        }
        false
    }

    pub(super) fn select_untap_step_permanent(&mut self, object: ObjectRef) {
        let Pending::UntapStepSelection(choice) = &mut self.state.pending else {
            unreachable!("untap step selection");
        };
        choice.selected.push(object);
        if choice.selected.len() == usize::from(choice.limit) {
            let Pending::UntapStepSelection(choice) =
                std::mem::replace(&mut self.state.pending, Pending::Priority)
            else {
                unreachable!("untap step selection");
            };
            self.commit_active_player_untaps(Some(&choice.selected), &[]);
            self.begin_step(Step::Upkeep);
            self.give_priority();
        }
    }

    // Collect all extra recipients against the same pre-untap world.
    fn other_untap_step_objects(&self) -> Vec<CardId> {
        use crate::cards::{CREATURE_KIND, LAND_KIND};
        let active = self.state.active;
        let also_untap = |fragment: &StaticAbilityFragment| {
            matches!(fragment, StaticAbilityFragment::UntapDuringOtherUntapSteps)
        };
        let also_untap_creatures = |fragment: &StaticAbilityFragment| {
            matches!(
                fragment,
                StaticAbilityFragment::UntapControlledCreaturesDuringOtherUntapSteps
            )
        };
        let also_untap_creatures_and_lands = |fragment: &StaticAbilityFragment| {
            matches!(
                fragment,
                StaticAbilityFragment::UntapControlledCreaturesAndLandsDuringOtherUntapSteps
            )
        };
        let also_untap_with_counters = |fragment: &StaticAbilityFragment| {
            matches!(
                fragment,
                StaticAbilityFragment::UntapControlledCreaturesWithPlusOneCountersDuringOtherUntapSteps
            )
        };
        let mut other = Vec::new();
        let also_untap_permanents = |fragment: &StaticAbilityFragment| {
            matches!(
                fragment,
                StaticAbilityFragment::UntapControlledPermanentsDuringOtherUntapSteps
            )
        };
        let mut other_kinds = 0;
        let mut other_with_counters = false;
        let mut other_permanents = false;
        let query = std::cell::LazyCell::new(|| self.characteristic_query());
        for &id in legality_work::rows(&self.state.static_sources) {
            let object = &self.state.objects[id as usize];
            if object.controller == active
                || !(object.zone == Zone::Battlefield
                    || object.zone == Zone::Command && object.card.is_emblem())
            {
                continue;
            }
            let groups = object.card.static_ability_groups();
            if object.tapped
                && groups
                    .iter()
                    .any(|group| group.fragments.iter().any(also_untap))
                && query.continuous_fragment_available(id, also_untap)
            {
                other.push(id);
            }
            if !other_permanents
                && groups
                    .iter()
                    .any(|group| group.fragments.iter().any(also_untap_permanents))
                && query.continuous_fragment_available(id, also_untap_permanents)
            {
                other_permanents = true;
            }
            if !other_permanents
                && other_kinds & LAND_KIND == 0
                && groups
                    .iter()
                    .any(|group| group.fragments.iter().any(also_untap_creatures_and_lands))
                && query.continuous_fragment_available(id, also_untap_creatures_and_lands)
            {
                other_kinds |= CREATURE_KIND | LAND_KIND;
            }
            if !other_permanents
                && other_kinds & CREATURE_KIND == 0
                && groups
                    .iter()
                    .any(|group| group.fragments.iter().any(also_untap_creatures))
                && query.continuous_fragment_available(id, also_untap_creatures)
            {
                other_kinds |= CREATURE_KIND;
            }
            if !other_permanents
                && other_kinds & CREATURE_KIND == 0
                && !other_with_counters
                && groups
                    .iter()
                    .any(|group| group.fragments.iter().any(also_untap_with_counters))
                && query.continuous_fragment_available(id, also_untap_with_counters)
            {
                other_with_counters = true;
            }
        }
        if other_permanents || other_kinds != 0 || other_with_counters {
            // Visit the union in object order. An individual off-turn
            // ability and a controller-wide one share one untap attempt.
            let individual = linear::card_ids(&other);
            other.clear();
            other.extend(
                self.state
                    .objects
                    .rows()
                    .enumerate()
                    .filter_map(|(id, object)| {
                        let id = id as CardId;
                        let mut eligible = other_kinds;
                        if other_with_counters && object.counters.plus_one != 0 {
                            eligible |= CREATURE_KIND;
                        }
                        (object.zone == Zone::Battlefield
                            && object.controller != active
                            && object.tapped
                            && (other_permanents
                                || individual.contains(id)
                                || eligible != 0 && query.kinds(id) & eligible != 0))
                            .then_some(id)
                    }),
            );
        }
        other
    }

    fn commit_active_player_untaps(
        &mut self,
        selected: Option<&[ObjectRef]>,
        declined: &[ObjectRef],
    ) {
        let active = self.state.active;
        let other = if self.state.static_sources.is_empty() {
            Vec::new()
        } else {
            ability_evaluation::during_visit(self, || self.other_untap_step_objects())
        };
        let count = if selected.is_none()
            && declined.is_empty()
            && other.is_empty()
            && !self.has_untap_rules()
        {
            let mut count = 0;
            for object in self.state.objects.iter_mut() {
                if object.zone == Zone::Battlefield && object.controller == active && object.untap()
                {
                    count += 1;
                }
            }
            count
        } else {
            let selected = selected.map(linear::IdSet::objects);
            let declined = linear::IdSet::objects(declined);
            let ids: Vec<_> = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(id, object)| {
                    let id = id as CardId;
                    let identity = linear::identity(Some(self.object_ref(id)));
                    (object.zone == Zone::Battlefield
                        && object.controller == active
                        && selected.as_ref().map_or_else(
                            || !declined.contains(identity),
                            |selected| selected.contains(identity),
                        ))
                    .then_some(id)
                })
                .chain(other)
                .collect();
            self.untap_objects(&ids, UntapCause::ControllerStep(active))
        };
        // CR701.43: all overlapping exertions for this player's next actual
        // untap expire together, even if another player now controls a recipient.
        self.expire_exertions(active);
        // These duration effects follow the current controller and end even
        // when the recipient was untapped or phased out during this step.
        self.expire_next_controller_untap_locks(active);
        if let Some(roles) = &mut self.state.roles {
            roles.next_untap_kind_locks[active.index()] = 0;
            roles.next_players_untap_locks[active.index()] = Default::default();
        }
        self.queue_untap_step_triggers(active, count);
    }

    fn queue_untap_step_triggers(&mut self, active: Player, amount: u64) {
        if amount == 0
            || !self.state.step_sources.iter().any(|&id| {
                self.has_trigger(id, |ability| {
                    ability.condition.event() == TriggerCondition::OwnUntapStepUntaps
                })
            })
        {
            return;
        }
        // CR502.4 and 503.1a: enqueue now and publish with upkeep triggers.
        for (source, grant) in self.indexed_trigger_sources(&self.state.step_sources) {
            if source.controller != active {
                continue;
            }
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() == TriggerCondition::OwnUntapStepUntaps
                    && self.queue_trigger_from(&source, index, grant.map(Box::new))
                {
                    self.state
                        .pending_trigger_mut()
                        .set_event_object(EventObjectView {
                            object: source.reference,
                            facts: EventObjectFacts::UntapStepCount(amount),
                            semantic_objects: None,
                            conniver_creature: None,
                            subtype_lki: None,
                        });
                }
            }
        }
    }
}
