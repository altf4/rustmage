//! Cold receipts of completed legal mana abilities inside a casting proposal.
//! Speculative funding never calls these hooks or owns these snapshots.
use super::*;
use cast_rollback_mana::{LifeGainReceipt, LifePaymentReceipt, ManaEvent, ManaEventKind};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ManaCapture {
    pub(super) before: State,
    before_bytes: usize,
    event: ManaEvent,
    produced: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaCapture {
    pub(super) fn bytes(&self) -> usize {
        self.before_bytes + self.event.bytes() + std::mem::size_of::<Self>()
            - std::mem::size_of::<State>()
            - std::mem::size_of::<ManaEvent>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn record_artifact_activation(
        &mut self,
        actor: Player,
        object: ObjectRef,
        began_as_artifact: bool,
    ) {
        if !began_as_artifact {
            return;
        }
        self.state.players[actor.index()]
            .turn_facts
            .artifact_activated_this_turn = true;
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
            && capture.event.actor == actor
            && capture.event.source() == object
        {
            capture.event.artifact_activation = true;
        }
    }
    fn start_cast_mana_capture(&mut self, actor: Player, kind: ManaEventKind, production: Mana) {
        let Some(mut rollback) = self.state.cast_rollback.take() else {
            return;
        };
        if rollback.replay.is_some() || rollback.capture.is_some() {
            self.state.cast_rollback = Some(rollback);
            return;
        }
        // Taking the rollback out first prevents recursively copying its checkpoint
        // and previous receipts into every cold recording snapshot.
        let checkpoint = Game {
            state: self.state.clone(),
            revision: 0,
            settled_handoff: None,
        };
        let before_bytes = checkpoint.state_bytes();
        let event = ManaEvent {
            id: u32::try_from(rollback.events.len()).capacity("mana receipt sequence exhausted"),
            actor,
            kind,
            artifact_activation: false,
            production,
            tap_bonus: [0; 6],
            tap_bonus_lots: Default::default(),
            recolor: None,
            time_removal: None,
            sacrifice_followup: false,
            damage: None,
            quality: None,
            spent_lots: Default::default(),
            counter_costs: Default::default(),
            counter_effect: None,
            entries: Default::default(),
            life_payments: Default::default(),
            life_gains: Default::default(),
            gain_followup: 0,
            shuffles: Default::default(),
            moves: Default::default(),
            allocations: Default::default(),
            triggers: Default::default(),
            delayed_stack_triggers: Default::default(),
            irreversible: false,
        };
        rollback.capture = Some(Box::new(ManaCapture {
            before: checkpoint.state,
            before_bytes,
            event,
            produced: false,
        }));
        self.state.cast_rollback = Some(rollback);
    }
    pub(super) fn begin_cast_mana_damage(&mut self) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        {
            capture.event.damage = Some(Box::default());
        }
    }

    pub(super) fn record_mana_damage_step(&mut self, step: cast_rollback_mana::ManaDamageStep) {
        if let Some(steps) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
            .and_then(|c| c.event.damage.as_mut())
        {
            steps.push(step);
        }
    }

    pub(super) fn capture_cast_mana_action(&mut self, actor: Player, action: &Action) {
        if self
            .state
            .cast_rollback
            .as_ref()
            .is_none_or(|r| r.replay.is_some() || r.capture.is_some())
        {
            return;
        }
        match *action {
            Action::TapMana { card } => {
                let mut production = [0; 6];
                production[ability_world::CharacteristicWorld::intrinsic_mana_color(self, card)
                    .or_rollback("intrinsic mana color")] = 1;
                self.start_cast_mana_capture(
                    actor,
                    ManaEventKind::Basic {
                        source: self.object_ref(card),
                    },
                    production,
                );
            }
            Action::TapGrantedMana {
                card,
                grantor,
                production,
            } => {
                let sacrifice = ability_world::CharacteristicWorld::granted_mana(self, card)
                    .into_iter()
                    .find(|g| {
                        g.source == grantor && g.production.accepts_at_start(self, card, production)
                    })
                    .or_rollback("legal granted mana receipt")
                    .sacrifice;
                self.start_cast_mana_capture(
                    actor,
                    ManaEventKind::Granted {
                        source: self.object_ref(card),
                        sacrifice,
                    },
                    production,
                );
            }
            Action::ActivateMana {
                card, production, ..
            }
            | Action::ActivateBorrowedMana {
                card, production, ..
            }
            | Action::ActivateGraveyardBorrowedMana {
                card, production, ..
            } => {
                // pay_activation_definition replaces this provisional kind with
                // the exact ordinary/borrowed definition before its first cost.
                self.start_cast_mana_capture(
                    actor,
                    ManaEventKind::Basic {
                        source: self.object_ref(card),
                    },
                    production,
                );
            }
            Action::ActivateInheritedMana {
                source, production, ..
            } => self.start_cast_mana_capture(actor, ManaEventKind::Basic { source }, production),
            _ => {}
        }
    }
    pub(super) fn capture_announced_cast_mana(&mut self, a: &Announcement) {
        if self
            .state
            .cast_rollback
            .as_ref()
            .is_none_or(|r| r.replay.is_some() || r.capture.is_some())
        {
            return;
        }
        let Some(production) = a.production else {
            return;
        };
        let additional = a.additional_cost().and_then(|spec| {
            use additional_costs::ManaCostObjects;
            let selection = if evidence::threshold(spec).is_some() {
                ManaCostObjects::from_slice(&a.evidence.as_ref()?.selected)
            } else if spec.kind == EffectChoiceKind::Forage {
                ManaCostObjects::from_slice(&a.forage.as_ref()?.selected)
            } else if matches!(spec.kind.payment_kind(), EffectChoiceKind::TapPermanents(_)) {
                ManaCostObjects::from_slice(a.additional_group.as_deref()?)
            } else {
                ManaCostObjects::One(a.additional?)
            };
            Some((spec, selection))
        });
        self.start_cast_mana_capture(
            a.item.controller,
            ManaEventKind::Activated {
                item: Box::new(a.item.clone()),
                payment: a.payment.unwrap_or([0; 6]),
                counters: a.counter_payment.clone(),
                additional,
            },
            production,
        );
    }
    pub(super) fn record_cast_mana_activation(
        &mut self,
        item: &SpellView,
        payment: Mana,
        counters: &Counters,
    ) {
        let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        else {
            return;
        };
        if let ManaEventKind::Basic { .. } = capture.event.kind {
            capture.event.kind = ManaEventKind::Activated {
                item: Box::new(item.clone()),
                payment,
                counters: counters.clone(),
                additional: None,
            };
        }
    }
    pub(super) fn record_cast_mana_source_counter_payment(
        &mut self,
        source: ObjectRef,
        paid: SourceCounterPaymentView,
    ) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
            && capture.event.source() == source
            && let ManaEventKind::Activated { item, .. } = &mut capture.event.kind
        {
            item.source_counter_payment = Some(paid);
        }
    }
    pub(super) fn record_cast_mana_sacrifice(&mut self) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|rollback| rollback.capture.as_mut())
        {
            capture.event.sacrifice_followup = true;
        }
    }
    pub(super) fn record_cast_mana_time_removal(&mut self, source: ObjectRef) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|rollback| rollback.capture.as_mut())
        {
            capture.event.time_removal = Some(source);
        }
    }
    pub(super) fn record_cast_mana_recolor(&mut self, colors: u8) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        {
            capture.event.recolor = Some(colors);
        }
    }
    pub(super) fn record_cast_mana_bonus(
        &mut self,
        actor: Player,
        bonus: &mana_tap_bonus::TapBonusOutput,
    ) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        {
            assert_eq!(capture.event.actor, actor);
            capture.event.tap_bonus_lots.extend_from_slice(&bonus.lots);
            for (amount, added) in capture.event.tap_bonus.iter_mut().zip(bonus.total) {
                *amount = amount
                    .checked_add(added)
                    .capacity("triggered mana receipt exhausted");
            }
        }
    }
    pub(super) fn record_cast_mana_production(
        &mut self,
        actor: Player,
        production: Mana,
        quality: Option<mana_lots::Quality>,
    ) {
        let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        else {
            return;
        };
        assert_eq!(capture.event.actor, actor);
        if capture.produced {
            assert_eq!(capture.event.production, production);
        } else {
            capture.event.production = production;
        }
        capture.event.quality = quality;
        capture.produced = true;
    }
    pub(super) fn record_cast_mana_spent_lots(
        &mut self,
        lots: &[mana_lots::Lot],
        allocations: &[Mana],
    ) {
        let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        else {
            return;
        };
        capture
            .event
            .spent_lots
            .extend(
                lots.iter()
                    .zip(allocations)
                    .filter_map(|(lot, &allocation)| {
                        (allocation != [0; 6]).then_some((lot.quality, allocation))
                    }),
            );
    }
    pub(super) fn record_cast_mana_entries(&mut self, batch: &entries::EntryBatch) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        {
            capture.event.entries.push(batch.clone());
        }
    }
    pub(super) fn record_cast_mana_counter_cost(
        &mut self,
        placements: &[replacements::CounterPlacement],
    ) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        {
            capture.event.counter_costs.push(placements.into());
        }
    }
    pub(super) fn record_cast_mana_counter_effect(
        &mut self,
        placements: &[replacements::CounterPlacement],
    ) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
            && let [placement] = placements
            && placement.amount.has_any()
        {
            if let Some(steps) = capture.event.damage.as_mut() {
                steps.push(cast_rollback_mana::ManaDamageStep::Place(Box::new(
                    placement.clone(),
                )));
                return;
            }
            assert!(capture.event.counter_effect.is_none());
            capture.event.counter_effect = Some(Box::new(placement.clone()));
        }
    }
    pub(super) fn record_cast_mana_life_payment(
        &mut self,
        player: Player,
        amount: i128,
        loss: life_loss::LossPlan,
        exiled: Option<Vec<ObjectRef>>,
    ) {
        let is_entry = self.state.entry_batch.is_some();
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        {
            let entry_index = is_entry.then_some(capture.event.entries.len());
            capture.event.life_payments.push(LifePaymentReceipt {
                player,
                amount,
                loss,
                entry_index,
                exiled: exiled.map(Into::into),
            });
        }
    }
    pub(super) fn record_mana_gain_followup(&mut self, amount: u16) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        {
            capture.event.gain_followup = amount;
        }
    }
    pub(super) fn record_cast_mana_life_gain(
        &mut self,
        player: Player,
        base: i128,
        plan: &life_gain::LifeGainPlan,
    ) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        {
            capture.event.life_gains.push(LifeGainReceipt {
                player,
                base,
                plan: plan.clone(),
            });
        }
    }
    pub(super) fn record_cast_mana_shuffle(&mut self, player: Player) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        {
            capture.event.irreversible = true;
            capture
                .event
                .shuffles
                .push((player, self.state.players[player.index()].library.clone()));
        }
    }
    pub(super) fn record_cast_mana_zone_plan(
        &mut self,
        before: &ObjectView,
        plan: &zone_replacements::Plan,
    ) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        {
            capture.event.moves.push((
                before.reference,
                plan.destination,
                plan.shuffle,
                plan.prevented,
                plan.completion,
                plan.meld_companion_first,
                plan.merge_order.clone(),
            ));
            capture.event.irreversible |= plan.shuffle.is_some()
                || plan.destination == Zone::Library
                || before.zone == Zone::Library && plan.destination != Zone::Stack;
        }
    }
    pub(super) fn record_cast_mana_delayed_stack_trigger(&mut self, trigger: &SpellView) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        {
            capture.event.delayed_stack_triggers.push(trigger.clone());
        }
    }
    pub(super) fn record_cast_mana_allocation(&mut self, id: CardId, generation: u64) {
        if let Some(capture) = self
            .state
            .cast_rollback
            .as_mut()
            .and_then(|r| r.capture.as_mut())
        {
            capture.event.allocations.push((id, generation));
        }
    }
    pub(super) fn finish_cast_mana_action(&mut self) {
        if self.state.entry_batch.is_some()
            || self.state.replacements.is_some()
            || self.mana_tap_bonus_pending()
        {
            return;
        }
        let Some(rollback) = self.state.cast_rollback.as_mut() else {
            return;
        };
        if rollback.capture.as_ref().is_none_or(|c| !c.produced) {
            return;
        }
        let mut capture = rollback.capture.take().or_rollback("capture");
        capture.event.triggers = self.state.pending_triggers
            [capture.before.pending_triggers.len()..]
            .to_vec()
            .into();
        rollback.events.push(capture.event);
    }
}
