//! Complete exact-counter allocation domains with bounded indexed representatives.
use super::*;
use crate::cards::{PlayerCounterKind, PlayerCounters};

/// Every exact legal allocation of the bounded player-counter removal choice.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PlayerCounterRemovalDomain {
    pub recipient: Player,
    pub available: PlayerCounters,
    pub maximum: u64,
}

impl PlayerCounterRemovalDomain {
    pub fn contains(&self, counters: &PlayerCounters) -> bool {
        counters.total() <= u128::from(self.maximum)
            && PlayerCounterKind::ALL
                .into_iter()
                .all(|kind| counters.get(kind) <= self.available.get(kind))
    }
}

/// Only the chooser sees selections before committing the simultaneous removal.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TargetPlayerCounterRemovalView {
    pub target: Player,
    pub maximum: u64,
    pub selected: PlayerCounters,
}

/// An untargeted allocation that commits only after every donor and amount are chosen.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DistributedCounterRemovalView {
    pub kind: CounterKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient: Option<ObjectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_destination: Option<ObjectRef>,
    /// Exact objects and requested amounts, sorted by object identity.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub selected: Vec<(ObjectRef, u64)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DistributedCounterRemoval {
    kind: CounterKind,
    recipient: Option<ObjectRef>,
    selected: SharedVec<(ObjectRef, u64)>,
    movement: Option<DistributedCounterMove>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct DistributedCounterMove {
    destination: ObjectRef,
    remaining: u64,
}

impl DistributedCounterRemoval {
    pub(super) fn view(&self) -> DistributedCounterRemovalView {
        DistributedCounterRemovalView {
            kind: self.kind,
            recipient: self.recipient,
            move_destination: self.movement.map(|movement| movement.destination),
            selected: self.selected.as_slice().to_vec(),
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum TargetCounterRemoval {
    Permanent(TargetCounterRemovalView),
    Player(TargetPlayerCounterRemovalView),
    Distributed(DistributedCounterRemoval),
}

impl TargetCounterRemoval {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + match self {
                Self::Permanent(choice) => choice.selected.owned_bytes(),
                Self::Player(_) => 0,
                Self::Distributed(choice) => {
                    std::mem::size_of::<Vec<(ObjectRef, u64)>>()
                        + choice.selected.len() * std::mem::size_of::<(ObjectRef, u64)>()
                }
            }
    }
}

/// Every allocation contained here removes those counters simultaneously from
/// the exact recipient. Named kinds are included, and totals use u128.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub struct CounterRemovalDomain {
    pub recipient: ObjectRef,
    pub available: Counters,
    pub minimum: u64,
    pub maximum: Option<u64>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CounterRemovalDomain {
    pub fn contains(&self, counters: &Counters) -> bool {
        let total = CounterAmounts::from(counters).total();
        CounterAmounts::from(&self.available).contains(counters)
            && total >= u128::from(self.minimum)
            && self
                .maximum
                .is_none_or(|maximum| total <= u128::from(maximum))
    }
    pub(super) fn representatives(&self, emit: &mut impl FnMut(Counters) -> bool) -> bool {
        let mut size = 1u128;
        for kind in CounterKind::ALL {
            size = size.saturating_mul(u128::from(self.available.get(kind)) + 1);
            if size > 64 {
                break;
            }
        }
        if size <= 64 {
            // The product is at most 64. Decode each ordinal in mixed
            // radix, preserving the earlier lexicographic emission order.
            for mut ordinal in 0..size {
                let mut counters = Counters::default();
                for kind in CounterKind::ALL.into_iter().rev() {
                    let width = u128::from(self.available.get(kind)) + 1;
                    counters.set(kind, (ordinal % width) as u64);
                    ordinal /= width;
                }
                if self.contains(&counters) && emit(counters) {
                    return true;
                }
            }
            return false;
        }
        let mut candidates = vec![Counters::default(), self.available.clone()];
        let mut minimum = self.minimum;
        let mut greedy = Counters::default();
        for kind in CounterKind::ALL {
            let available = self.available.get(kind);
            if available == 0 {
                continue;
            }
            candidates.push(Counters::of(kind, 1));
            candidates.push(Counters::of(
                kind,
                self.maximum.map_or(available, |n| n.min(available)),
            ));
            let amount = minimum.min(available);
            greedy.set(kind, amount);
            minimum -= amount;
        }
        candidates.push(greedy);
        for (index, counters) in candidates.iter().enumerate() {
            if self.contains(counters)
                && !legality_work::rows(&candidates[..index]).contains(counters)
                && emit(counters.clone())
            {
                return true;
            }
        }
        false
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub fn counter_removal_domain(&self) -> Option<CounterRemovalDomain> {
        self.check_work(|| self.read_counter_removal_domain())
            .flatten()
    }
    fn read_counter_removal_domain(&self) -> Option<CounterRemovalDomain> {
        if self.state.outcome.is_some()
            || !matches!(self.state.pending, Pending::TargetCounterRemoval { .. })
        {
            return None;
        }
        let resolution = self.state.resolving.as_ref()?;
        match resolution.target_counter_removal.as_deref()? {
            TargetCounterRemoval::Permanent(choice) => (self.on_battlefield(choice.target.card)
                && self.object_ref(choice.target.card) == choice.target)
                .then(|| CounterRemovalDomain {
                    recipient: choice.target,
                    available: self.counter_amounts(choice.target.card).to_owned(),
                    minimum: choice.minimum,
                    maximum: choice.maximum,
                }),
            TargetCounterRemoval::Distributed(choice) => {
                let recipient = choice.recipient?;
                let count = self.available_distributed_counter_removal(
                    resolution.item.controller,
                    recipient,
                    choice.kind,
                    choice.movement,
                );
                Some(CounterRemovalDomain {
                    recipient,
                    available: Counters::of(choice.kind, count),
                    minimum: 0,
                    maximum: None,
                })
            }
            TargetCounterRemoval::Player(_) => None,
        }
    }
    pub fn player_counter_removal_domain(&self) -> Option<PlayerCounterRemovalDomain> {
        if self.state.outcome.is_some()
            || !matches!(self.state.pending, Pending::TargetCounterRemoval { .. })
        {
            return None;
        }
        let TargetCounterRemoval::Player(choice) = self
            .state
            .resolving
            .as_ref()?
            .target_counter_removal
            .as_deref()?
        else {
            return None;
        };
        Some(PlayerCounterRemovalDomain {
            recipient: choice.target,
            available: self.state.players[choice.target.index()].player_counters(),
            maximum: choice.maximum,
        })
    }

    pub(super) fn visit_player_counter_removal(
        &self,
        choice: &TargetPlayerCounterRemovalView,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        if emit(Action::FinishTargetCounterRemoval) {
            return true;
        }
        choice.selected.total() < u128::from(choice.maximum)
            && PlayerCounterKind::ALL.into_iter().any(|counter| {
                choice.selected.get(counter)
                    < self.state.players[choice.target.index()].player_counter(counter)
                    && emit(Action::SelectTargetPlayerCounter { counter })
            })
    }

    fn available_distributed_counter_removal(
        &self,
        player: Player,
        object: ObjectRef,
        kind: CounterKind,
        movement: Option<DistributedCounterMove>,
    ) -> u64 {
        if movement
            .is_some_and(|movement| movement.destination == object || movement.remaining == 0)
        {
            return 0;
        }
        if self
            .state
            .objects
            .get(object.card as usize)
            .is_some_and(|donor| {
                donor.zone == Zone::Battlefield
                    && donor.generation == object.generation
                    && donor.controller == player
            })
        {
            let count = self.counter_count(object.card, kind);
            if count != 0 && (movement.is_some() || self.is_creature(object.card)) {
                return count.min(movement.map_or(u64::MAX, |movement| movement.remaining));
            }
        }
        0
    }

    fn distributed_counter_donors(
        &self,
        player: Player,
        kind: CounterKind,
        movement: Option<DistributedCounterMove>,
    ) -> impl Iterator<Item = ObjectRef> + '_ {
        legality_work::rows(&self.state.objects)
            .iter()
            .enumerate()
            .filter_map(move |(id, _)| {
                let object = self.object_ref(id as CardId);
                (self.available_distributed_counter_removal(player, object, kind, movement) != 0)
                    .then_some(object)
            })
    }

    pub(super) fn start_distributed_counter_removal(
        &mut self,
        player: Player,
        kind: CounterKind,
    ) -> bool {
        self.start_distributed_counter_selection(player, kind, None)
    }

    pub(super) fn start_distributed_counter_movement(&mut self, item: &SpellView) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let destination = source.object;
        let kind = CounterKind::PlusOne;
        if !self.on_battlefield(destination.card)
            || self.object_ref(destination.card) != destination
            || replacements::counter_kind_prohibited(self, destination, kind)
        {
            return false;
        }
        let remaining = u64::MAX - self.counter_count(destination.card, kind);
        self.start_distributed_counter_selection(
            item.controller,
            kind,
            Some(DistributedCounterMove {
                destination,
                remaining,
            }),
        )
    }

    fn start_distributed_counter_selection(
        &mut self,
        player: Player,
        kind: CounterKind,
        movement: Option<DistributedCounterMove>,
    ) -> bool {
        if let Some(facts) = &mut self.state.active_resolution_mut().facts {
            facts.removed_counter_amount = 0;
        }
        if self
            .distributed_counter_donors(player, kind, movement)
            .next()
            .is_none()
        {
            return false;
        }
        self.start_target_counter_removal(
            player,
            TargetCounterRemoval::Distributed(DistributedCounterRemoval {
                kind,
                recipient: None,
                selected: SharedVec::default(),
                movement,
            }),
        );
        true
    }

    pub(super) fn visit_distributed_counter_removal(
        &self,
        player: Player,
        choice: &DistributedCounterRemoval,
        proposed: Option<&Action>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        if choice.recipient.is_some() {
            let domain = self
                .read_counter_removal_domain()
                .or_rollback("distributed counter removal domain");
            return match proposed {
                Some(Action::ChooseCounterRemoval { counters }) => {
                    domain.contains(counters)
                        && emit(Action::ChooseCounterRemoval {
                            counters: counters.clone(),
                        })
                }
                Some(_) => false,
                None => domain.representatives(&mut |counters| {
                    emit(Action::ChooseCounterRemoval { counters })
                }),
            };
        }
        match proposed {
            Some(Action::ChooseEffectObject { object }) => {
                return self.available_distributed_counter_removal(
                    player,
                    *object,
                    choice.kind,
                    choice.movement,
                ) != 0
                    && choice
                        .selected
                        .search_ordered_key(object, |row| row.0)
                        .is_err()
                    && emit(Action::ChooseEffectObject { object: *object });
            }
            Some(Action::FinishTargetCounterRemoval) => {
                return emit(Action::FinishTargetCounterRemoval);
            }
            Some(_) => return false,
            None => {}
        }
        if emit(Action::FinishTargetCounterRemoval) {
            return true;
        }
        // Both streams are already ordered by exact object identity. Advance
        // through selected donors once while emitting the original menu order.
        let mut selected = choice.selected.iter().map(|row| row.0).peekable();
        self.distributed_counter_donors(player, choice.kind, choice.movement)
            .any(|object| {
                while selected.peek().is_some_and(|&prior| prior < object) {
                    selected.next();
                }
                selected.peek() != Some(&object) && emit(Action::ChooseEffectObject { object })
            })
    }

    pub(super) fn select_distributed_counter_donor(
        &mut self,
        object: ObjectRef,
    ) -> Result<(), Error> {
        let TargetCounterRemoval::Distributed(choice) = self.target_counter_removal_mut()? else {
            return Err(Error::InvalidState("distributed counter removal"));
        };
        choice.recipient = Some(object);
        Ok(())
    }

    pub(super) fn choose_permanent_counter_removal(
        &mut self,
        counters: Counters,
    ) -> Result<(), Error> {
        match self.target_counter_removal_mut()? {
            TargetCounterRemoval::Permanent(choice) => choice.selected = counters,
            TargetCounterRemoval::Distributed(choice) => {
                let object = choice
                    .recipient
                    .take()
                    .ok_or(Error::InvalidState("counter donor"))?;
                let amount = counters.get(choice.kind);
                if amount != 0 {
                    let Err(position) = choice.selected.search_ordered_key(&object, |row| row.0)
                    else {
                        unreachable!("each donor is allocated once");
                    };
                    choice.selected.insert(position, (object, amount));
                    if let Some(movement) = &mut choice.movement {
                        movement.remaining -= amount;
                    }
                }
                return Ok(());
            }
            TargetCounterRemoval::Player(_) => {
                return Err(Error::InvalidState("permanent counter removal"));
            }
        }
        self.finish_target_counter_removal();
        Ok(())
    }

    pub(super) fn start_target_counter_removal(
        &mut self,
        player: Player,
        choice: TargetCounterRemoval,
    ) {
        self.state.active_resolution_mut().target_counter_removal = Some(Box::new(choice));
        self.state.pending = Pending::TargetCounterRemoval { player };
    }

    pub(super) fn target_counter_removal_mut(
        &mut self,
    ) -> Result<&mut TargetCounterRemoval, Error> {
        self.state
            .resolving
            .as_mut()
            .ok_or(Error::InvalidState("active resolution"))?
            .target_counter_removal
            .as_deref_mut()
            .ok_or(Error::InvalidState("target counter removal"))
    }

    pub(super) fn visible_target_counter_removal(
        &self,
        owns_choice: bool,
    ) -> Option<&TargetCounterRemoval> {
        if !owns_choice || !matches!(self.state.pending, Pending::TargetCounterRemoval { .. }) {
            return None;
        }
        self.state
            .resolving
            .as_ref()?
            .target_counter_removal
            .as_deref()
    }

    pub(super) fn finish_target_counter_removal(&mut self) {
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .target_counter_removal
            .take()
            .or_rollback("target counter removal");
        match *choice {
            TargetCounterRemoval::Distributed(choice) if choice.movement.is_some() => {
                let movement = choice.movement.or_rollback("counter movement destination");
                if !choice.selected.is_empty() {
                    let player = self.state.active_resolution().item.controller;
                    self.move_plus_one_counters_from_cohort(
                        movement.destination,
                        player,
                        choice.selected,
                    );
                }
            }
            TargetCounterRemoval::Distributed(mut choice) => {
                let player = self.state.active_resolution().item.controller;
                // Freeze all removable amounts before changing any object.
                for (object, amount) in &mut choice.selected {
                    *amount = (*amount).min(self.available_distributed_counter_removal(
                        player,
                        *object,
                        choice.kind,
                        None,
                    ));
                }
                let mut removed = 0;
                for (object, amount) in choice.selected {
                    self.pay_counters(object.card, &Counters::of(choice.kind, amount));
                    removed += u128::from(amount);
                }
                if removed != 0 {
                    self.state
                        .active_resolution_mut()
                        .facts
                        .get_or_insert_default()
                        .removed_counter_amount = removed;
                }
            }
            TargetCounterRemoval::Player(choice) => {
                self.state.players[choice.target.index()].remove_player_counters(choice.selected)
            }
            TargetCounterRemoval::Permanent(choice) => {
                if self.on_battlefield(choice.target.card)
                    && self.object_ref(choice.target.card) == choice.target
                {
                    self.pay_counters(choice.target.card, &choice.selected);
                    if !choice.selected.is_empty() {
                        let resolution = self.state.active_resolution();
                        if let Some(Instruction::MayRemoveAnySourceCounterReflexive(ability)) =
                            resolution.program.get(resolution.pc - 1)
                        {
                            let ability = *ability;
                            let item = resolution.item.clone();
                            self.queue_reflexive(&item, ability, None);
                        }
                    }
                }
            }
        }
        self.run_program();
    }
}
