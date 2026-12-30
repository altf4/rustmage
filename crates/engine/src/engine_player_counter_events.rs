//! Owned player-counter event identities for replacement-aware simultaneous batches.
//! A redirect or split never merges with another pending event, even if the
//! resulting player and counter kind coincide.
use super::*;
use crate::cards::PlayerCounterKind;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct EffectIdentity {
    pub origin_stack_id: u64,
    pub index: u16,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PlayerCounterEvent {
    pub id: u64,
    pub player: Player,
    pub kind: PlayerCounterKind,
    pub amount: u64,
    /// The event that established the turn's poison prohibition can continue
    /// through the remaining replacement effects.
    pub applied_poison_limit: bool,
    pub effect_origin: u64,
    pub applied_self: legality_work::Rows<EffectIdentity>,
    pub applied_external: legality_work::Rows<(ObjectRef, u16)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CounterDestination {
    pub player: Player,
    pub kind: PlayerCounterKind,
    pub amount: u64,
}
#[derive(Clone, Copy, Default)]
pub(super) struct PlayerCounterReceipt {
    pub amount: u64,
    pub events: usize,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct PlayerCounterEvents {
    next_id: u64,
    events: legality_work::Rows<PlayerCounterEvent>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl PlayerCounterEvents {
    pub fn push(
        &mut self,
        player: Player,
        kind: PlayerCounterKind,
        amount: u64,
        effect_origin: u64,
    ) -> u64 {
        let id = self.allocate_id();
        self.events.push(PlayerCounterEvent {
            id,
            player,
            kind,
            amount,
            applied_poison_limit: false,
            effect_origin,
            applied_self: Default::default(),
            applied_external: Default::default(),
        });
        id
    }
    fn allocate_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id = self
            .next_id
            .checked_add(1)
            .capacity("player counter event identities exhausted");
        id
    }
    pub fn events(&self) -> &[PlayerCounterEvent] {
        &self.events
    }
    /// Recompute APNAP among unprocessed descendants after a redirection.
    pub fn prioritize_active_from(&mut self, first: usize, active: Player) {
        let mut suffix = self.events.split_off(first);
        linear::order(&mut suffix, |event| u128::from(event.player != active));
        self.events.append(&mut suffix);
    }
    pub fn event_mut(&mut self, index: usize) -> &mut PlayerCounterEvent {
        &mut self.events[index]
    }
    pub fn receipts(&self) -> [[PlayerCounterReceipt; 5]; 2] {
        let mut receipts = [[PlayerCounterReceipt::default(); 5]; 2];
        for event in &self.events {
            if event.amount == 0 {
                continue;
            }
            let receipt = &mut receipts[event.player.index()][event.kind.index()];
            receipt.amount = receipt
                .amount
                .checked_add(event.amount)
                .capacity("player counter event total exhausted");
            receipt.events += 1;
        }
        receipts
    }
    /// Replace one event with zero or more distinct descendants. Applied effects
    /// are inherited by every descendant, and exact origin identity is retained.
    pub fn apply_self(
        &mut self,
        event_id: u64,
        effect: EffectIdentity,
        outcomes: &[CounterDestination],
    ) -> bool {
        let Some(index) = self.events.iter().position(|event| event.id == event_id) else {
            return false;
        };
        let event = &self.events[index];
        if event.effect_origin != effect.origin_stack_id || event.applied_self.contains(&effect) {
            return false;
        }
        let mut applied = event.applied_self.clone();
        applied.push(effect);
        let inherited_external = event.applied_external.clone();
        let origin = event.effect_origin;
        let applied_poison_limit = event.applied_poison_limit;
        let mut descendants = Vec::with_capacity(outcomes.len());
        for outcome in outcomes {
            let id = self.allocate_id();
            descendants.push(PlayerCounterEvent {
                id,
                player: outcome.player,
                kind: outcome.kind,
                amount: outcome.amount,
                applied_poison_limit,
                effect_origin: origin,
                applied_self: applied.clone(),
                applied_external: inherited_external.clone(),
            });
        }
        self.events.splice(index..=index, descendants);
        true
    }
    pub fn mark_external(&mut self, event_id: u64, effect: (ObjectRef, u16)) -> bool {
        let Some(event) = self.events.iter_mut().find(|event| event.id == event_id) else {
            return false;
        };
        if event.applied_external.contains(&effect) {
            return false;
        }
        event.applied_external.push(effect);
        true
    }
    /// Heap-owned initialized elements; the containing batch owns the inline struct.
    pub fn owned_bytes(&self) -> usize {
        self.events.len() * std::mem::size_of::<PlayerCounterEvent>()
            + self
                .events
                .iter()
                .map(|event| {
                    event.applied_self.len() * std::mem::size_of::<EffectIdentity>()
                        + event.applied_external.len() * std::mem::size_of::<(ObjectRef, u16)>()
                })
                .sum::<usize>()
    }
}
