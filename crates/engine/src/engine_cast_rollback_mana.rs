//! Selective CR733.1 reversal of completed, frozen mana events.
//! These cold actual-event reconstructions never participate in funding search.
use super::*;
use additional_costs::ManaCostObjects;
use cast_rollback::CastRollback;
use std::collections::VecDeque;
use zone_replacements::{ZoneMoveCompletion, ZoneShuffle};
type FrozenShuffle = (Player, SharedVec<CardId>);

fn shuffle_bytes<'a>(shuffles: impl Iterator<Item = &'a FrozenShuffle>) -> usize {
    shuffles
        .map(|(_, cards)| {
            std::mem::size_of::<FrozenShuffle>() + std::mem::size_of_val(cards.as_slice())
        })
        .sum()
}

type FrozenZoneMove = (
    ObjectRef,
    Zone,
    Option<ZoneShuffle>,
    bool,
    Option<ZoneMoveCompletion>,
    bool,
    Option<Box<legality_work::Rows<ObjectRef>>>,
);

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ManaEventKind {
    Basic {
        source: ObjectRef,
    },
    Granted {
        source: ObjectRef,
        sacrifice: bool,
    },
    Activated {
        item: Box<SpellView>,
        payment: Mana,
        counters: Counters,
        additional: Option<(AdditionalCost, ManaCostObjects)>,
    },
}
/// The actual result of one payment, before any later payment changes the library.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LifePaymentReceipt {
    pub player: Player,
    pub amount: i128,
    pub loss: life_loss::LossPlan,
    pub entry_index: Option<usize>,
    pub exiled: Option<legality_work::Rows<ObjectRef>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LifeGainReceipt {
    pub player: Player,
    pub base: i128,
    pub plan: life_gain::LifeGainPlan,
}

impl LifeGainReceipt {
    fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.plan.heap_bytes()
    }
}
/// Settled consequences of damage from a completed mana ability. A later
/// rollback can retain the producer while reversing a different mana ability
/// that created or removed a replacement effect.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ManaDamageStep {
    Deal {
        event: DamageEvent,
        permanent: Option<PermanentDamageResult>,
    },
    LifeTotals {
        losses: [life_loss::LossPlan; 2],
        lifelink_events: usize,
        order: [Player; 2],
    },
    ExcessControllers(u8),
    RemoveShield(ObjectRef),
    RemoveCounters {
        recipient: ObjectRef,
        kind: CounterKind,
        amount: u64,
    },
    ConsumeRecipientPrevention {
        id: u64,
        event: DamageEvent,
        prevented: u64,
    },
    ConsumePrevention {
        id: u64,
        event: DamageEvent,
        prevented: i128,
    },
    Heal {
        recipient: ObjectRef,
        removed: i128,
    },
    Place(Box<replacements::CounterPlacement>),
    Mill(Player, u128),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ManaEvent {
    pub id: u32,
    pub actor: Player,
    pub kind: ManaEventKind,
    /// A retained event also retains its original artifact-activation history.
    pub artifact_activation: bool,
    pub production: Mana,
    /// Mana produced by triggered mana abilities after this event.
    pub tap_bonus: Mana,
    pub tap_bonus_lots: legality_work::Rows<(mana_lots::Quality, Mana)>,
    pub recolor: Option<u8>,
    /// The source actually lost a Time counter after this mana was produced.
    pub time_removal: Option<ObjectRef>,
    /// The resolved mana ability attempted to sacrifice its source after production.
    pub sacrifice_followup: bool,
    pub damage: Option<Box<legality_work::Rows<ManaDamageStep>>>,
    pub quality: Option<mana_lots::Quality>,
    pub spent_lots: legality_work::Rows<(mana_lots::Quality, Mana)>,
    /// Fully replaced, ordered activation-cost placements from the actual event.
    pub counter_costs: legality_work::Rows<legality_work::Rows<replacements::CounterPlacement>>,
    /// The actual source placement after production, including its replacements.
    pub counter_effect: Option<Box<replacements::CounterPlacement>>,
    pub entries: legality_work::Rows<entries::EntryBatch>,
    pub life_payments: legality_work::Rows<LifePaymentReceipt>,
    pub life_gains: legality_work::Rows<LifeGainReceipt>,
    /// The actual post-production gain, before applying the recorded replacements.
    pub gain_followup: u16,
    /// Library order after each completed shuffle, shared with the original
    /// event until a later movement detaches the library.
    pub shuffles: legality_work::Rows<FrozenShuffle>,
    pub moves: legality_work::Rows<FrozenZoneMove>,
    pub allocations: legality_work::Rows<(CardId, u64)>,
    pub triggers: legality_work::Rows<SpellView>,
    /// Waiting callbacks retain the actual activation packet and departure facts.
    pub delayed_stack_triggers: legality_work::Rows<SpellView>,
    pub irreversible: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaEvent {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.damage.as_ref().map_or(0, |steps| {
                std::mem::size_of::<Vec<ManaDamageStep>>()
                    + steps.len() * std::mem::size_of::<ManaDamageStep>()
                    + steps
                        .iter()
                        .map(|step| match step {
                            ManaDamageStep::LifeTotals { losses, .. } => losses
                                .iter()
                                .map(|p| {
                                    p.transforms.len()
                                        * std::mem::size_of::<(ObjectRef, Option<Card>)>()
                                })
                                .sum(),
                            ManaDamageStep::Place(p) => {
                                std::mem::size_of_val(p.as_ref()) + p.amount.owned_bytes()
                            }
                            _ => 0,
                        })
                        .sum::<usize>()
            })
            + self
                .entries
                .iter()
                .map(entries::EntryBatch::bytes)
                .sum::<usize>()
            + self
                .triggers
                .iter()
                .chain(&self.delayed_stack_triggers)
                .map(|item| std::mem::size_of::<SpellView>() + item.owned_bytes())
                .sum::<usize>()
            + (self.spent_lots.len() + self.tap_bonus_lots.len())
                * std::mem::size_of::<(mana_lots::Quality, Mana)>()
            + self
                .counter_costs
                .iter()
                .map(|batch| {
                    std::mem::size_of::<Vec<replacements::CounterPlacement>>()
                        + batch.len() * std::mem::size_of::<replacements::CounterPlacement>()
                        + batch.iter().map(|p| p.amount.owned_bytes()).sum::<usize>()
                })
                .sum::<usize>()
            + self.counter_effect.as_ref().map_or(0, |p| {
                std::mem::size_of::<replacements::CounterPlacement>() + p.amount.owned_bytes()
            })
            + shuffle_bytes(self.shuffles.iter())
            + self.moves.len() * std::mem::size_of::<FrozenZoneMove>()
            + self
                .moves
                .iter()
                .map(|m| {
                    m.6.as_ref().map_or(0, |v| {
                        std::mem::size_of::<Vec<ObjectRef>>() + std::mem::size_of_val(v.as_slice())
                    })
                })
                .sum::<usize>()
            + self
                .life_gains
                .iter()
                .map(LifeGainReceipt::bytes)
                .sum::<usize>()
            + self
                .life_payments
                .iter()
                .map(|p| {
                    std::mem::size_of::<LifePaymentReceipt>()
                        + p.loss.transforms.len() * std::mem::size_of::<(ObjectRef, Option<Card>)>()
                        + p.exiled
                            .as_ref()
                            .map_or(0, |cards| cards.len() * std::mem::size_of::<ObjectRef>())
                })
                .sum::<usize>()
            + self.allocations.len() * std::mem::size_of::<(CardId, u64)>()
            + match &self.kind {
                ManaEventKind::Activated {
                    item,
                    counters,
                    additional,
                    ..
                } => {
                    std::mem::size_of::<SpellView>()
                        + item.owned_bytes()
                        + counters.owned_bytes()
                        + match additional {
                            Some((_, ManaCostObjects::Group(group))) => {
                                group.len() * std::mem::size_of::<ObjectRef>()
                            }
                            _ => 0,
                        }
                }
                _ => 0,
            }
    }
    pub(super) fn source(&self) -> ObjectRef {
        match &self.kind {
            ManaEventKind::Basic { source } | ManaEventKind::Granted { source, .. } => *source,
            ManaEventKind::Activated { item, .. } => {
                item.source.or_rollback("mana activation has source").object
            }
        }
    }
    fn payment(&self) -> Mana {
        match &self.kind {
            ManaEventKind::Activated { payment, .. } => *payment,
            _ => [0; 6],
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct ActiveManaReplay {
    counter_costs: VecDeque<legality_work::Rows<replacements::CounterPlacement>>,
    entries: VecDeque<entries::EntryBatch>,
    life_payments: VecDeque<LifePaymentReceipt>,
    life_gains: VecDeque<LifeGainReceipt>,
    entries_seen: usize,
    shuffles: VecDeque<FrozenShuffle>,
    moves: VecDeque<FrozenZoneMove>,
    allocations: VecDeque<(CardId, u64)>,
    failed: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ManaReplay {
    pub(super) current: State,
    current_bytes: usize,
    index: usize,
    active: Option<Box<ActiveManaReplay>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaReplay {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.current_bytes
            + self.active.as_ref().map_or(0, |active| {
                std::mem::size_of::<ActiveManaReplay>()
                    + active
                        .entries
                        .iter()
                        .map(entries::EntryBatch::bytes)
                        .sum::<usize>()
                    + shuffle_bytes(active.shuffles.iter())
                    + active.moves.len() * std::mem::size_of::<FrozenZoneMove>()
                    + active
                        .moves
                        .iter()
                        .map(|m| {
                            m.6.as_ref().map_or(0, |v| {
                                std::mem::size_of::<Vec<ObjectRef>>()
                                    + std::mem::size_of_val(v.as_slice())
                            })
                        })
                        .sum::<usize>()
                    + active
                        .life_gains
                        .iter()
                        .map(LifeGainReceipt::bytes)
                        .sum::<usize>()
                    + active
                        .life_payments
                        .iter()
                        .map(|p| {
                            std::mem::size_of::<LifePaymentReceipt>()
                                + p.loss.transforms.len()
                                    * std::mem::size_of::<(ObjectRef, Option<Card>)>()
                                + p.exiled.as_ref().map_or(0, |cards| {
                                    cards.len() * std::mem::size_of::<ObjectRef>()
                                })
                        })
                        .sum::<usize>()
                    + active.allocations.len() * std::mem::size_of::<(CardId, u64)>()
                    + active
                        .counter_costs
                        .iter()
                        .map(|batch| {
                            std::mem::size_of::<Vec<replacements::CounterPlacement>>()
                                + batch.len()
                                    * std::mem::size_of::<replacements::CounterPlacement>()
                                + batch.iter().map(|p| p.amount.owned_bytes()).sum::<usize>()
                        })
                        .sum::<usize>()
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ManaRollbackView {
    pub event: u32,
    pub index: u32,
    pub total: u32,
    pub source: ObjectRef,
    pub definition: Card,
    pub production: Mana,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mountain_bonus: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub land_tap_bonus: Option<Mana>,
    pub payment: Mana,
    pub irreversible: bool,
    pub can_keep: bool,
    pub can_reverse: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn start_mana_rollback(
        &mut self,
        mut rollback: Box<CastRollback>,
        current: State,
    ) -> bool {
        if rollback.events.is_empty() {
            return false;
        }
        let checkpoint = Game {
            state: current,
            revision: 0,
            settled_handoff: None,
        };
        let current_bytes = checkpoint.state_bytes();
        rollback.replay = Some(Box::new(ManaReplay {
            current: checkpoint.state,
            current_bytes,
            index: 0,
            active: None,
        }));
        self.state = rollback.before.clone();
        self.restore_public_hand_knowledge(
            &rollback.replay.as_ref().or_rollback("replay").current,
            &rollback.public_hand_cards,
            &rollback.obscured_hand_cards,
        );
        self.restore_public_face_down(
            &rollback.replay.as_ref().or_rollback("replay").current,
            &rollback.public_face_down,
            &rollback.obscured_face_down,
        );
        let player = rollback.player;
        self.state.cast_rollback = Some(rollback);
        self.state.pending = Pending::ManaRollback { player };
        true
    }
    pub(super) fn mana_rollback_view(&self, viewer: Player) -> Option<ManaRollbackView> {
        if !matches!(self.state.pending, Pending::ManaRollback { .. }) {
            return None;
        }
        let rollback = self.state.cast_rollback.as_ref()?;
        if !self.shares_information(viewer, rollback.player) {
            return None;
        }
        let replay = rollback.replay.as_ref()?;
        let event = rollback.events.get(replay.index)?;
        let source = event.source();
        let definition = match &event.kind {
            ManaEventKind::Activated { item, .. } => item.source?.card,
            _ => self.state.objects[source.card as usize].card,
        };
        Some(ManaRollbackView {
            event: event.id,
            index: replay.index as u32,
            total: rollback.events.len() as u32,
            source,
            definition,
            production: event.production,
            mountain_bonus: (event.tap_bonus[3] > 0).then_some(event.tap_bonus[3]),
            land_tap_bonus: event
                .tap_bonus
                .iter()
                .enumerate()
                .any(|(i, &amount)| i != 3 && amount > 0)
                .then_some(event.tap_bonus),
            payment: event.payment(),
            irreversible: event.irreversible,
            can_keep: self.mana_rollback_option(true),
            can_reverse: self.mana_rollback_option(false),
        })
    }
    pub(super) fn visit_mana_rollback_actions(
        &self,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        for keep in [false, true] {
            if self.mana_rollback_option(keep) && emit(Action::ChooseManaRollback { keep }) {
                return true;
            }
        }
        false
    }
    fn mana_rollback_option(&self, keep: bool) -> bool {
        let Some(rollback) = self.state.cast_rollback.as_ref() else {
            return false;
        };
        let Some(replay) = rollback.replay.as_ref() else {
            return false;
        };
        let Some(event) = rollback.events.get(replay.index) else {
            return false;
        };
        if !keep {
            // An irreversible event may depend on any earlier receipt. Freeze
            // that prefix, then let the player reverse each remaining activation.
            // Never try subsets or replay hypothetical later choices.
            return !rollback.events[replay.index..]
                .iter()
                .any(|event| event.irreversible);
        }
        let mut branch = self.clone();
        branch.replay_completed_mana_event(event)
    }
    pub(super) fn choose_mana_rollback(&mut self, keep: bool) {
        let (event, last) = {
            let rollback = self
                .state
                .cast_rollback
                .as_ref()
                .or_rollback("cast rollback");
            let replay = rollback.replay.as_ref().or_rollback("replay");
            (
                rollback.events[replay.index].clone(),
                replay.index + 1 == rollback.events.len(),
            )
        };
        if keep {
            assert!(
                self.replay_completed_mana_event(&event),
                "validated frozen mana retention"
            );
        }
        self.state
            .cast_rollback
            .as_mut()
            .or_rollback("cast rollback")
            .replay
            .as_mut()
            .or_rollback("replay")
            .index += 1;
        if last {
            let mut rollback = self.state.cast_rollback.take().or_rollback("cast rollback");
            let replay = rollback.replay.take().or_rollback("replay");
            // Retaining an irreversible shuffle never draws again. Keep the
            // committed chance state even if the replayed library is identical
            // and needs no further zone restoration.
            if rollback.events.iter().any(|e| !e.shuffles.is_empty()) {
                self.state.rng = replay.current.rng;
                self.state
                    .search_chance
                    .clone_from(&replay.current.search_chance);
            }
            self.state.pending = rollback.before.pending.clone();
            self.complete_cast_rollback_restore(
                &replay.current,
                rollback.spell,
                &rollback.public_hand_cards,
                &rollback.obscured_hand_cards,
                &rollback.public_face_down,
                &rollback.obscured_face_down,
            );
        }
    }
    fn prepare_frozen_mana_spend(
        &mut self,
        event: &ManaEvent,
        purpose: mana_lots::Purpose,
    ) -> bool {
        let payment = event.payment();
        if payment == [0; 6] {
            return true;
        }
        let purpose = purpose.with_live_characteristics(self, event.actor);
        let pool = self.state.players[event.actor.index()].mana.map(u128::from);
        let lots = self.mana_lots(event.actor);
        let ordinary = mana_lots::ordinary(pool, lots);
        let mut allocations = legality_work::table([0; 6], lots.len());
        let mut ordinary_payment = payment;
        for &(quality, amounts) in &event.spent_lots {
            let Some(index) = lots.iter().position(|lot| lot.quality == quality) else {
                return false;
            };
            if !quality.eligible(purpose) {
                return false;
            }
            for color in 0..6 {
                if amounts[color] > ordinary_payment[color]
                    || u128::from(allocations[index][color]) + u128::from(amounts[color])
                        > lots[index].amounts[color]
                {
                    return false;
                }
                allocations[index][color] += amounts[color];
                ordinary_payment[color] -= amounts[color];
            }
        }
        if (0..6).any(|i| u128::from(ordinary_payment[i]) > ordinary[i]) {
            return false;
        }
        if !lots.is_empty() {
            self.state
                .mana_lots
                .as_mut()
                .or_rollback("mana lots")
                .replay = Some(allocations.into());
        }
        true
    }
    fn retained_damage_recipient_exists(&self, recipient: ObjectRef) -> bool {
        self.on_battlefield(recipient.card) && self.object_ref(recipient.card) == recipient
    }

    fn replay_mana_damage_step(&mut self, step: &ManaDamageStep) -> bool {
        match step {
            ManaDamageStep::Deal { event, permanent } => {
                if let Some(hit) = permanent {
                    let recipient = hit.recipient;
                    if !self.retained_damage_recipient_exists(recipient)
                        || self.counter_count(recipient.card, CounterKind::Loyalty)
                            < hit.loyalty_removed
                        || self.counter_count(recipient.card, CounterKind::Defense)
                            < hit.defense_removed
                    {
                        return false;
                    }
                }
                self.apply_settled_damage(event, *permanent);
                self.record_combat_and_excess_damage(std::slice::from_ref(event));
            }
            ManaDamageStep::LifeTotals {
                losses,
                lifelink_events,
                order,
            } => {
                if !losses.iter().all(|plan| self.retained_loss_possible(plan)) {
                    return false;
                }
                self.commit_and_observe_loss_plans_caused_by(losses, *order, false);
                for _ in 0..*lifelink_events {
                    // Read the completed lifelink receipts in their original
                    // commit order, after the simultaneous life replacements.
                    let gain = self
                        .state
                        .cast_rollback
                        .as_mut()
                        .and_then(|r| r.replay.as_mut())
                        .and_then(|r| r.active.as_mut())
                        .and_then(|active| active.life_gains.pop_front());
                    let Some(gain) = gain else {
                        return false;
                    };
                    if !self.retained_life_gain_possible(&gain.plan) {
                        return false;
                    }
                    self.commit_life_gain_plan_caused_by(gain.player, &gain.plan, false);
                }
            }
            ManaDamageStep::ExcessControllers(controllers) => {
                self.state.excess_damage_controllers |= controllers;
            }
            ManaDamageStep::RemoveShield(r) => {
                if !self.retained_damage_recipient_exists(*r)
                    || self.counter_count(r.card, CounterKind::Shield) == 0
                {
                    return false;
                }
                self.remove_shield(r.card);
            }
            ManaDamageStep::RemoveCounters {
                recipient,
                kind,
                amount,
            } => {
                if !self.retained_damage_recipient_exists(*recipient)
                    || self.counter_count(recipient.card, *kind) < *amount
                {
                    return false;
                }
                self.pay_counters(recipient.card, &Counters::of(*kind, *amount));
            }
            ManaDamageStep::ConsumeRecipientPrevention {
                id,
                event,
                prevented,
            } => {
                if !self.consume_recipient_prevention(*id, event, *prevented) {
                    return false;
                }
                // The fresh damage event has its own subsequent receipt.
                self.remove_spent_damage_follow_up(*id);
            }
            ManaDamageStep::ConsumePrevention {
                id,
                event,
                prevented,
            } => {
                if self.source_prevention_amount(*id, event) != Some(*prevented) {
                    return false;
                }
                // Any immediate damage has its own subsequent Deal receipt.
                let _ = self.consume_source_prevention(*id, event, *prevented);
            }
            ManaDamageStep::Heal { recipient, removed } => {
                if !self.retained_damage_recipient_exists(*recipient)
                    || self.state.objects[recipient.card as usize].damage < *removed
                {
                    return false;
                }
                self.state.objects[recipient.card as usize].damage -= *removed;
            }
            ManaDamageStep::Place(p) => {
                return self.retained_damage_recipient_exists(p.object)
                    && self.apply_frozen_mana_counter_placements(
                        p.object,
                        p.placed_by,
                        std::slice::from_ref(p.as_ref()),
                    );
            }
            ManaDamageStep::Mill(player, count) => self.mill_after_damage(*player, *count),
        }
        true
    }
    fn replay_completed_mana_event(&mut self, event: &ManaEvent) -> bool {
        // A reversed library cast has already restored its spell. The original
        // mana event happened while that spell was on the stack, so exclude it
        // from library costs and shuffles until the next rollback decision.
        let held = self.state.cast_rollback.as_ref().and_then(|cast| {
            let id = cast.spell as usize;
            let object = cast.before.objects.get(id)?;
            if object.zone != Zone::Library
                || cast.replay.as_ref()?.current.objects.get(id)?.zone == Zone::Library
            {
                return None;
            }
            let owner = object.owner;
            let library = &self.state.players[owner.index()].library;
            let slot = library.iter().position(|&card| card == cast.spell)?;
            Some((owner, slot, library.len() - 1 - slot))
        });
        let Some((owner, slot, from_top)) = held else {
            return self.replay_mana_receipts(event);
        };
        // The shuffle affects the library below this card. Preserve explicit
        // knowledge of this exact incarnation, including private looks. A
        // continuous reveal is evaluated separately by the visibility rules.
        let i = owner.index();
        let public = self
            .state
            .explore_data
            .as_ref()
            .and_then(|s| s.known_top[i]);
        let private = self
            .state
            .library_top
            .as_ref()
            .and_then(|s| s.private_known_top.as_ref())
            .and_then(|tops| tops[i]);
        let spell = self.state.players[i].library.remove(slot);
        let valid = self.replay_mana_receipts(event);
        let library = &mut self.state.players[i].library;
        let restored = library.len().saturating_sub(from_top);
        library.insert(restored, spell);
        if self.top_library_card(owner) == Some(spell) {
            let object = self.object_ref(spell);
            if public == Some(object) {
                self.remember_library_top(owner, object);
            }
            if let Some((seen, witnesses)) = private
                && seen == object
            {
                self.remember_library_top_witnesses(owner, object, witnesses);
            }
        }
        valid
    }
    fn replay_mana_receipts(&mut self, event: &ManaEvent) -> bool {
        // Completion checks inspect fixed paid resources, not an ability's
        // present guard or the production its current characteristics would yield.
        let source = event.source();
        let Some(object) = self.state.objects.get(source.card as usize) else {
            return false;
        };
        let purpose = match &event.kind {
            ManaEventKind::Activated { item, .. } => self.purpose_for_item(item),
            _ => mana_lots::Purpose::Other,
        };
        let mut forage = None;
        let mut evidence = None;
        match &event.kind {
            ManaEventKind::Basic { .. } | ManaEventKind::Granted { .. } => {
                if self.object_ref(source.card) != source
                    || object.zone != Zone::Battlefield
                    || object.tapped
                    || (matches!(
                        event.kind,
                        ManaEventKind::Granted {
                            sacrifice: true,
                            ..
                        }
                    ) && ability_world::CharacteristicWorld::sacrifice_payment_prohibited(
                        self,
                        source.card,
                    ))
                {
                    return false;
                }
            }
            ManaEventKind::Activated {
                item,
                counters,
                additional,
                ..
            } => {
                let StackKind::ActivatedAbility { ability } = item.kind else {
                    return false;
                };
                let definition = item
                    .source
                    .or_rollback("mana activation has source")
                    .card
                    .activation(ability);
                let cost = definition.cost;
                let life_cost =
                    i128::from(cost.life) + i128::from(item.mana_activation_life_increase);
                if (life_cost != 0 && self.state.players[event.actor.index()].life < life_cost)
                    || !life_loss::activation_payment_allowed(
                        self,
                        definition,
                        ActivationCostRoute::Printed,
                        item.mana_activation_life_increase,
                    )
                    || (cost.sacrifice
                        && ability_world::CharacteristicWorld::sacrifice_payment_prohibited(
                            self,
                            source.card,
                        ))
                {
                    return false;
                }
                let source_cost = cost.tap
                    || cost.sacrifice
                    || cost.discard
                    || cost.exile_self
                    || definition.puts_source_on_library_bottom()
                    || cost.remove.is_some()
                    || definition.all_source_counter_cost().is_some()
                    || cost.loyalty.is_some()
                    || definition.exerts();
                if source_cost
                    && (self.object_ref(source.card) != source
                        || object.zone != definition.source_zone()
                        || (cost.tap && object.tapped)
                        || !self.counter_amounts(source.card).contains(counters))
                {
                    return false;
                }
                if let Some((kind, available)) = definition
                    .all_source_counter_payment(counters, self.counter_amounts(source.card))
                    && !item.source_counter_payment.is_some_and(|receipt| {
                        receipt.paid && receipt.kind == kind && receipt.amount <= available
                    })
                {
                    return false;
                }
                if let Some((spec, selection)) = additional
                    && let Some(threshold) = evidence::threshold(*spec)
                {
                    let objects = selection.objects();
                    let Some(total) = self
                        .evidence_selection_total(event.actor, Some(source), objects)
                        .filter(|&total| total >= u128::from(threshold))
                    else {
                        return false;
                    };
                    evidence = Some(evidence::EvidenceSelection {
                        player: event.actor,
                        threshold,
                        excluded: Some(source),
                        source_exiles: Box::default(),
                        selected: objects.into(),
                        total,
                        complete: true,
                        paid: false,
                        optional: false,
                        skip_to: 0,
                        ward: false,
                    });
                } else if let Some((spec, selection)) = additional {
                    let objects = selection.objects();
                    let (spec, forage_route) = if spec.kind == EffectChoiceKind::Forage {
                        let route = match objects.len() {
                            1 => ForageRoute::Food,
                            3 => ForageRoute::ExileThree,
                            _ => return false,
                        };
                        (
                            route.mana_cost().or_rollback("forage mana cost").0,
                            Some(route),
                        )
                    } else {
                        (*spec, None)
                    };
                    let kind = spec.kind.payment_kind();
                    let amount = match kind {
                        EffectChoiceKind::ExileGraveyard if forage_route.is_some() => 3,
                        EffectChoiceKind::Sacrifice | EffectChoiceKind::ExileGraveyard => 1,
                        EffectChoiceKind::TapPermanents(amount) => amount as usize,
                        _ => return false,
                    };
                    let mut seen = linear::IdSet::default();
                    if objects.len() != amount
                        || objects.iter().any(|&object| {
                            !seen.insert(linear::identity(Some(object)))
                                || (matches!(kind, EffectChoiceKind::TapPermanents(_))
                                    && cost.tap
                                    && object == source)
                                || !self.additional_candidate(spec, event.actor, source, object)
                        })
                    {
                        return false;
                    }
                    forage = forage_route.map(|route| forage::ForageSelection {
                        route: Some(route),
                        selected: objects.into(),
                        skip_to: 0,
                    });
                }
            }
        }
        if !self.prepare_frozen_mana_spend(event, purpose) {
            return false;
        }
        let trigger_count = self.state.pending_triggers.len();
        let stack_id = self.state.next_stack_id;
        self.state
            .cast_rollback
            .as_mut()
            .or_rollback("cast rollback")
            .replay
            .as_mut()
            .or_rollback("replay")
            .active = Some(Box::new(ActiveManaReplay {
            counter_costs: event
                .counter_costs
                .iter()
                .map(|batch| batch.to_vec().into())
                .collect(),
            entries: event.entries.to_vec().into(),
            life_payments: event.life_payments.to_vec().into(),
            life_gains: event.life_gains.to_vec().into(),
            entries_seen: 0,
            shuffles: event.shuffles.to_vec().into(),
            moves: event.moves.to_vec().into(),
            allocations: event.allocations.to_vec().into(),
            failed: false,
        }));
        match &event.kind {
            ManaEventKind::Basic { .. } => self.tap_objects_as(event.actor, &[source.card]),
            ManaEventKind::Granted { sacrifice, .. } => {
                self.tap_objects_as(event.actor, &[source.card]);
                if *sacrifice {
                    self.sacrifice_payment_batch(&[(event.actor, source.card)]);
                }
            }
            ManaEventKind::Activated {
                item,
                payment,
                counters,
                additional,
            } => {
                // Match actual announcement order: source tap/mana/counter
                // costs precede an external sacrifice; graveyard exile and a
                // separate tap cost are paid before those source costs. The
                // replay hooks apply the frozen replacement/entry/trigger
                // receipts for the real operation.
                let sacrifice = additional.as_ref().is_some_and(|(spec, _)| {
                    spec.kind.payment_kind() == EffectChoiceKind::Sacrifice
                });
                if forage.is_none()
                    && evidence.is_none()
                    && !sacrifice
                    && let Some((spec, selection)) = additional
                {
                    if matches!(spec.kind.payment_kind(), EffectChoiceKind::TapPermanents(_)) {
                        let cards = selection
                            .objects()
                            .iter()
                            .map(|object| object.card)
                            .collect::<Vec<_>>();
                        self.tap_objects_as(event.actor, &cards);
                    } else {
                        self.move_object(selection.objects()[0].card, Zone::Exile);
                    }
                }
                let mut item = (**item).clone();
                if self
                    .pay_activation(&mut item, *payment, counters.clone())
                    .is_some()
                {
                    return false;
                }
                if let Some(selection) = &evidence {
                    self.commit_evidence(selection, source, None);
                } else if let Some(selection) = &forage {
                    self.commit_forage(event.actor, selection, false);
                } else if sacrifice && let Some((_, selection)) = additional {
                    self.sacrifice_payment_batch(&[(event.actor, selection.objects()[0].card)]);
                }
                self.commit_activation_use(&item);
            }
        }
        if let Some(colors) = event.recolor
            && self.object_ref(source.card) == source
            && self.on_battlefield(source.card)
        {
            self.set_color_effects(
                &[source.card],
                colors,
                crate::cards::AnimationDuration::EndOfTurn,
            );
        }
        self.add_quality_mana(event.actor, event.production, event.quality);
        if event.tap_bonus != [0; 6] {
            self.add_mana(event.actor, event.tap_bonus);
            self.add_tap_bonus_lots(event.actor, &event.tap_bonus_lots);
        }
        if event
            .time_removal
            .is_some_and(|source| !self.remove_mana_time_counter(source))
        {
            return false;
        }
        if event.sacrifice_followup {
            // Retain the original decision to sacrifice and replay the frozen zone plan.
            // Reversing a prior receipt can leave a different number of counters.
            if self.object_ref(source.card) != source
                || self.state.objects[source.card as usize].controller != event.actor
                || ability_world::CharacteristicWorld::sacrifice_prohibited(self, source.card)
            {
                return false;
            }
            self.sacrifice_batch_caused(&[(event.actor, source.card)], Some(event.actor), false);
        }
        if event.gain_followup != 0 {
            // Retaining a mana ability retains its original condition and replacement order.
            self.gain_life_from_mana_ability(event.actor, i128::from(event.gain_followup));
        }
        if let Some(steps) = &event.damage {
            for step in steps.iter() {
                if !self.replay_mana_damage_step(step) {
                    return false;
                }
            }
        }
        if let Some(placement) = event.counter_effect.as_deref()
            && !self.apply_frozen_mana_counter_placements(
                source,
                event.actor,
                std::slice::from_ref(placement),
            )
        {
            return false;
        }
        let active = self
            .state
            .cast_rollback
            .as_mut()
            .or_rollback("cast rollback")
            .replay
            .as_mut()
            .or_rollback("replay")
            .active
            .take()
            .or_rollback("active");
        if active.failed
            || !active.counter_costs.is_empty()
            || !active.entries.is_empty()
            || !active.life_payments.is_empty()
            || !active.life_gains.is_empty()
            || !active.shuffles.is_empty()
            || !active.moves.is_empty()
            || !active.allocations.is_empty()
            || self.state.entry_batch.is_some()
            || self.state.replacements.is_some()
        {
            return false;
        }
        self.state.pending_triggers.truncate(trigger_count);
        self.state.next_stack_id = stack_id;
        if let ManaEventKind::Activated { item, .. } = &event.kind {
            self.state.next_stack_id = self.state.next_stack_id.max(
                item.id
                    .checked_add(1)
                    .capacity("retained activation IDs exhausted"),
            );
        }
        if let ManaEventKind::Activated { item, .. } = &event.kind
            && let StackKind::ActivatedAbility { ability } = item.kind
            && item
                .source
                .is_some_and(|source| source.card.activation(ability).exhaust)
        {
            self.state.players[event.actor.index()]
                .turn_facts
                .exhaust_activated_this_turn = true;
        }
        self.state.players[event.actor.index()]
            .turn_facts
            .artifact_activated_this_turn |= event.artifact_activation;
        for trigger in &event.triggers {
            if matches!(trigger.kind, StackKind::TriggeredAbility { .. })
                && trigger.triggered_ability().condition.event()
                    == TriggerCondition::SelfSacrificedDuringEmergeCast
            {
                // A retained sacrifice survives the reversal of the cast it was funding.
                continue;
            }
            // Retained mana carries its actual observer packet and consumed limit;
            // an undone event carries neither. Do not recompute its past witnesses.
            self.restore_retained_trigger_use(trigger);
            self.state.next_stack_id = self.state.next_stack_id.max(
                trigger
                    .id
                    .checked_add(1)
                    .capacity("retained trigger IDs exhausted"),
            );
            self.state.pending_triggers.push(trigger.clone());
        }
        for trigger in &event.delayed_stack_triggers {
            self.push_delayed_stack_trigger(trigger.clone());
        }
        true
    }
    pub(super) fn take_frozen_mana_counter_cost(
        &mut self,
    ) -> Option<Option<Vec<replacements::CounterPlacement>>> {
        let active = self
            .state
            .cast_rollback
            .as_mut()?
            .replay
            .as_mut()?
            .active
            .as_mut()?;
        let batch = active.counter_costs.pop_front();
        if batch.is_none() {
            active.failed = true;
        }
        Some(batch.map(Into::into))
    }
    pub(super) fn fail_frozen_mana_replay(&mut self) {
        if let Some(active) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.replay.as_mut())
            .and_then(|r| r.active.as_mut())
        {
            active.failed = true;
        }
    }
    pub(super) fn replay_frozen_mana_entries(&mut self) -> bool {
        let Some(active) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.replay.as_mut())
            .and_then(|r| r.active.as_mut())
        else {
            return false;
        };
        let Some(mut batch) = active.entries.pop_front() else {
            active.failed = true;
            return true;
        };
        batch.resume = None;
        batch.replacement_resume = None;
        let index = active.entries_seen;
        active.entries_seen += 1;
        loop {
            let next = self
                .state
                .cast_rollback
                .as_ref()
                .or_rollback("cast rollback")
                .replay
                .as_ref()
                .or_rollback("replay")
                .active
                .as_ref()
                .or_rollback("active")
                .life_payments
                .front()
                .cloned();
            let Some(payment) = next.filter(|p| p.entry_index == Some(index)) else {
                break;
            };
            if self.state.players[payment.player.index()].life < payment.amount {
                self.state
                    .cast_rollback
                    .as_mut()
                    .or_rollback("cast rollback")
                    .replay
                    .as_mut()
                    .or_rollback("replay")
                    .active
                    .as_mut()
                    .or_rollback("active")
                    .failed = true;
                return true;
            }
            // The still-entering objects are excluded from library replacement.
            self.state.entry_batch = Some(Box::new(batch.clone()));
            self.pay_life(payment.player, payment.amount);
            self.state.entry_batch = None;
        }
        self.commit_entries(batch);
        true
    }
    pub(super) fn take_frozen_mana_life_payment(&mut self) -> Option<Option<LifePaymentReceipt>> {
        let is_entry = self.state.entry_batch.is_some();
        let active = self
            .state
            .cast_rollback
            .as_mut()?
            .replay
            .as_mut()?
            .active
            .as_mut()?;
        let payment = active.life_payments.pop_front();
        if payment
            .as_ref()
            .is_none_or(|p| p.entry_index.is_some() != is_entry)
        {
            active.failed = true;
            return Some(None);
        }
        Some(payment)
    }
    pub(super) fn take_frozen_mana_life_gain(
        &mut self,
        player: Player,
        base: i128,
    ) -> Option<life_gain::LifeGainPlan> {
        let active = self
            .state
            .cast_rollback
            .as_mut()?
            .replay
            .as_mut()?
            .active
            .as_mut()?;
        match active.life_gains.pop_front() {
            Some(receipt)
                if receipt.player == player
                    && receipt.base == base
                    && self.retained_life_gain_possible(&receipt.plan) =>
            {
                Some(receipt.plan)
            }
            _ => {
                self.fail_frozen_mana_replay();
                Some(life_gain::LifeGainPlan::default())
            }
        }
    }

    /// Replay the completed event, including in probes for an admissible
    /// suffix. Never let a new simulation seed change an earlier shuffle.
    pub(super) fn replay_frozen_mana_shuffle(&mut self, player: Player) -> bool {
        let Some(active) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.replay.as_mut())
            .and_then(|r| r.active.as_mut())
        else {
            return false;
        };
        let Some((owner, order)) = active.shuffles.pop_front() else {
            active.failed = true;
            return true;
        };
        if owner != player {
            active.failed = true;
            return true;
        }
        // Other costs may have been reversed. Move only cards present in both
        // libraries, retaining the slots of any restored cards.
        let library = &mut self.state.players[player.index()].library;
        let mut present = linear::IdSet::default();
        let mut shuffled = linear::IdSet::default();
        for &id in library.iter() {
            present.insert(id);
        }
        for &id in order.iter() {
            shuffled.insert(id);
        }
        let slots = library.iter_mut().filter(|id| shuffled.contains(**id));
        let retained = order.iter().filter(|id| present.contains(**id));
        for (slot, &card) in slots.zip(retained) {
            *slot = card;
        }
        true
    }
    pub(super) fn replay_frozen_mana_zone_plan(
        &mut self,
        source: ObjectRef,
        _requested: Zone,
    ) -> Option<zone_replacements::Plan> {
        let active = self
            .state
            .cast_rollback
            .as_mut()?
            .replay
            .as_mut()?
            .active
            .as_mut()?;
        let Some((
            expected,
            destination,
            shuffle,
            prevented,
            completion,
            meld_companion_first,
            merge_order,
        )) = active.moves.pop_front()
        else {
            active.failed = true;
            return None;
        };
        if expected != source {
            active.failed = true;
        }
        Some(zone_replacements::Plan {
            completion,
            token_sources: None,
            destination,
            prevented,
            shuffle,
            // Exact actual reflexive packets are restored from ManaEvent.triggers;
            // replay must not recompute their old replacement-source witnesses.
            reflexive: None,
            meld_companion_first,
            merge_order,
            library_index: None,
        })
    }
    pub(super) fn replay_frozen_mana_copy_slot(&mut self) -> Option<(CardId, u64)> {
        let active = self
            .state
            .cast_rollback
            .as_mut()?
            .replay
            .as_mut()?
            .active
            .as_mut()?;
        let Some((id, generation)) = active.allocations.pop_front() else {
            active.failed = true;
            return None;
        };
        // Preserve actual identities even if an earlier reversed event had created
        // an object. Inert copy slots represent those now unused allocations.
        while self.state.objects.len() < id as usize {
            let mut empty = self.state.objects[0];
            empty.zone = Zone::Outside;
            empty.copy_kind = CopyKind::Card;
            empty.generation = 0;
            empty.attached_to = None;
            empty.attached_to_player = None;
            empty.counters = InitialCounters::default();
            empty.loyalty_usage = LoyaltyUsage::UNUSED;
            let slot = self.state.objects.len() as CardId;
            self.state.objects.push(empty);
            self.state.free_tokens.push(slot);
        }
        if let Some(object) = self.state.objects.get(id as usize)
            && object.zone != Zone::Outside
        {
            self.state
                .cast_rollback
                .as_mut()?
                .replay
                .as_mut()?
                .active
                .as_mut()?
                .failed = true;
        }
        self.state.free_tokens.retain(|&slot| slot != id);
        Some((id, generation))
    }
}
