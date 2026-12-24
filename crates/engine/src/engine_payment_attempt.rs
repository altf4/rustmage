//! Payment context derived from ordinary announcements and their suspended frames.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AttemptStage {
    Declare,
    GenerateMana,
    PayCosts,
    Recover,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AttemptView {
    /// Owned by the payer and stable during replay, including when a snapshot
    /// restore changed the external revision. Context holds the stack identity.
    pub attempt_id: u64,
    pub parent_attempt_id: Option<u64>,
    pub player: Player,
    pub context: Option<u64>,
    pub source: Option<ObjectRef>,
    pub ability: Option<u16>,
    pub stage: AttemptStage,
    pub locked_cost: Option<ManaCost>,
    pub mana_window_closed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AttemptOutcome {
    Completed,
    Recovering,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AttemptOutcomeView {
    pub attempt_id: u64,
    pub player: Player,
    pub source: Option<ObjectRef>,
    pub ability: Option<u16>,
    pub turn: u64,
    pub outcome: AttemptOutcome,
}

impl State {
    fn interrupted_payment(&self) -> Option<&State> {
        self.zone_rules.as_ref()?.choice_checkpoint()
    }

    fn payment_parent(&self) -> Option<&Announcement> {
        self.mana_announcement_stack
            .as_ref()?
            .last()
            .map(|p| &p.announcement)
    }

    pub(super) fn root_announcement(&self) -> Option<&Announcement> {
        self.mana_announcement_stack
            .as_ref()
            .and_then(|s| s.first())
            .map(|p| &p.announcement)
            .or(self.announcing.as_ref())
    }

    fn payment_root(&self) -> Option<&Announcement> {
        self.root_announcement()
            .filter(|a| a.pay_window && !a.trigger)
    }

    fn recovering_payment(&self) -> Option<&Announcement> {
        self.cast_rollback
            .as_ref()?
            .replay
            .as_ref()?
            .current
            .payment_root()
    }
}

impl Announcement {
    fn payment_ability(&self) -> Option<u16> {
        match self.item.kind {
            StackKind::ActivatedAbility { ability } => Some(ability),
            _ => None,
        }
    }

    fn receipt(&self, turn: u32, outcome: AttemptOutcome) -> AttemptOutcomeView {
        AttemptOutcomeView {
            attempt_id: self.attempt_id,
            player: self.item.controller,
            source: self.item.source.map(|s| s.object),
            ability: self.payment_ability(),
            turn: turn.into(),
            outcome,
        }
    }
}

impl Game {
    /// The exact engine checks payment feasibility during action generation in
    /// every game. Keep this caller entry point without adding a second filter
    /// based on the subset of sources the optional helper can operate.
    pub fn new_with_proposal_affordability(config: Config) -> Result<Self, Error> {
        Self::new(config)
    }

    // Activation costs spend mana before counter replacements and the
    // player's choice of tapped creatures to untap (e.g. Halo Fountain).
    pub(super) fn activation_mana_spent(&self, a: &Announcement) -> bool {
        matches!(a.item.kind, StackKind::ActivatedAbility { .. })
            && (self
                .state
                .activation_payment
                .as_ref()
                .is_some_and(|p| p.item.id == a.item.id)
                || matches!(self.state.pending, Pending::AdditionalCost { .. })
                    && a.additional_cost().is_some_and(|spec| {
                        matches!(spec.kind, EffectChoiceKind::UntapCreatures(_))
                    }))
    }

    pub fn attempt_view(&self, viewer: Player) -> Option<AttemptView> {
        let interrupted = self.state.interrupted_payment();
        let state = interrupted.unwrap_or(&self.state);
        let recovering = state.recovering_payment();
        let a = recovering.or(state.announcing.as_ref())?;
        if !a.pay_window || a.trigger || !self.shares_information(viewer, a.item.controller) {
            return None;
        }
        let closed = recovering.is_some()
            || interrupted.is_some()
            || self.cast_costs_mana_paid()
            || self.activation_mana_spent(a)
            || a.additional_paid
            || a.convoke.is_some()
            || matches!(self.state.pending, Pending::ManaLotSpend { .. });
        let stage = if recovering.is_some() {
            AttemptStage::Recover
        } else if a.total_cost.is_none() {
            AttemptStage::Declare
        } else if closed {
            AttemptStage::PayCosts
        } else {
            AttemptStage::GenerateMana
        };
        Some(AttemptView {
            attempt_id: a.attempt_id,
            parent_attempt_id: state.payment_parent().map(|p| p.attempt_id),
            player: a.item.controller,
            context: recovering.is_none().then_some(a.item.id),
            source: a.item.source.map(|s| s.object),
            ability: a.payment_ability(),
            stage,
            locked_cost: if recovering.is_none() {
                a.total_cost
            } else {
                None
            },
            mana_window_closed: closed,
        })
    }

    pub fn last_attempt_outcome_view(&self, viewer: Player) -> Option<AttemptOutcomeView> {
        if let Some(a) = self.state.recovering_payment()
            && self.shares_information(viewer, a.item.controller)
        {
            return Some(a.receipt(self.state.turn, AttemptOutcome::Recovering));
        }
        self.state.last_attempt_outcome[viewer.index()]
    }

    /// Record at the normal action boundary, so raw, indexed and assisted
    /// payments have the same receipts. Suspending a parent never completes it.
    pub(super) fn record_payment_transition(&mut self, before: &State) {
        let before = before.interrupted_payment().unwrap_or(before);
        // Record receipts only for committed actions. A low-level rollback
        // first restores its complete checkpoint, including payment metadata.
        // A later ChooseManaRollback finishes from the saved pre-replay state.
        if let Some(rollback) = &before.cast_rollback
            && self.state.cast_rollback.is_none()
        {
            let current = rollback.replay.as_ref().map_or(before, |r| &r.current);
            if let Some(root) = current.payment_root()
                && self.state.payment_sequence[root.item.controller.index()] < root.attempt_id
            {
                // The restored counter predates the root. Preserve all IDs
                // already observed by its payer, including nested activations.
                self.state.payment_sequence = current.payment_sequence;
                self.record_payment_outcome(root.receipt(current.turn, AttemptOutcome::Failed));
                return;
            }
        }
        if let Some(a) = self.state.announcing.as_mut()
            && a.pay_window
            && !a.trigger
            && a.attempt_id == 0
        {
            let payer = a.item.controller;
            let sequence = &mut self.state.payment_sequence[payer.index()];
            *sequence = sequence
                .checked_add(1)
                .capacity("payment identity exhausted");
            a.attempt_id = *sequence;
            for viewer in [Player::P0, Player::P1] {
                if self.shares_information(viewer, payer) {
                    self.state.last_attempt_outcome[viewer.index()] = None;
                }
            }
        }
        let Some(a) = before
            .announcing
            .as_ref()
            .filter(|a| a.pay_window && !a.trigger)
        else {
            return;
        };
        let active = |a: &Announcement| a.item.id;
        if self.state.announcing.as_ref().map(active) == Some(a.item.id)
            || self.state.payment_parent().map(active) == Some(a.item.id)
            || self.state.recovering_payment().is_some()
        {
            return;
        }
        if self.state.stack.iter().any(|item| item.id == a.item.id)
            || a.production.is_some()
                && self.state.announcing.as_ref().map(active) == before.payment_parent().map(active)
        {
            self.record_payment_outcome(a.receipt(before.turn, AttemptOutcome::Completed));
        }
    }

    // Keep one private receipt per viewer. Acquiring control later cannot
    // retroactively reveal the other seat's earlier private payments.
    fn record_payment_outcome(&mut self, receipt: AttemptOutcomeView) {
        for viewer in [Player::P0, Player::P1] {
            if self.shares_information(viewer, receipt.player) {
                self.state.last_attempt_outcome[viewer.index()] = Some(receipt);
            }
        }
    }
}
