//! An automatic plan supplies a concrete witness for the entire payment.
//! Plain basic lands can use that witness directly. More complicated
//! producers must also pass the same check as a manual tap.

use super::*;

/// Valid only for this sequence, in this order, starting at this revision.
/// It never authorizes a non-tap action. The actual payment still goes
/// through the ordinary domain, parent-payment and mana-lot checks.
pub(in crate::engine) struct TapTrace<'a> {
    revision: u64,
    attempt: u64,
    actions: &'a [Action],
    basic: bool,
}

impl FundingState<'_> {
    fn proposed_tap(&self, goal: &FundingGoal, action: &Action) -> Option<FundingMove> {
        let card = match *action {
            Action::TapMana { card }
            | Action::TapGrantedMana { card, .. }
            | Action::ActivateMana { card, .. } => card,
            _ => return None,
        };
        #[cfg(feature = "test-support")]
        auto_tap::PROJECTIONS.set(auto_tap::PROJECTIONS.get() + 1);
        let source = self.resources.iter().position(|r| r.id == card)?;
        // Use the same public action shape and once-per-activation checks as
        // action_moves. Do not open a nested mana or object payment.
        self.mana_moves_for(goal, Some(source), Some(action))
            .steps
            .into_iter()
            .find(|step| {
                step.external.is_none()
                    && step.payment == [0; 6]
                    && !step.has_pending_cost()
                    && self.action(step) == *action
            })
    }
}

impl Game {
    fn tap_world<'g>(&'g self, a: &Announcement, goal: &FundingGoal) -> FundingState<'g> {
        let mut state =
            FundingState::from_game_with_convoke(self, goal, self.item_convoke(&a.item));
        state.set_tap_payment(a.tap_payment());
        state
    }

    pub(in crate::engine) fn prove_tap_trace<'a>(
        &self,
        actions: &'a [Action],
    ) -> Option<TapTrace<'a>> {
        let a = self.state.announcing.as_ref()?;
        let proof = TapTrace {
            revision: self.revision(),
            attempt: a.attempt_id,
            actions,
            // New mana can create bookkeeping for the tapped lands. That
            // alone does not invalidate the proof for this fixed trace.
            basic: self.plain_basic_board() && self.mana_lots(a.item.controller).is_empty(),
        };
        if actions.is_empty() {
            return Some(proof);
        }
        let goal = self.funding_goal(a);
        let mut state = self.tap_world(a, &goal);
        if state.has_contributions() {
            return None;
        }
        // Keep one successor. An ambiguous replacement or a failed step
        // gives the choice back to the player. Never try a different plan.
        for action in actions {
            let step = state.proposed_tap(&goal, action)?;
            let mut successor = None;
            state.visit_applied(&step, &mut |next| {
                if next.search_obligations(&goal) {
                    successor = Some(next.clone());
                }
                true
            });
            state = successor?;
        }
        let evidence = a.evidence.as_ref().map(|e| e.threshold);
        (state.can_finish(&goal, evidence, &state.planner_payment(&goal))
            && state.cost_completion())
        .then_some(proof)
    }
}

impl TapTrace<'_> {
    /// Recheck source identity and readiness in the live branch. A source,
    /// output or payment that changed since projection invalidates the trace.
    pub(in crate::engine) fn validates(&self, game: &Game, action: &Action) -> bool {
        let Some(a) = game.state.announcing.as_ref() else {
            return false;
        };
        let index = game
            .revision()
            .checked_sub(self.revision)
            .and_then(|n| usize::try_from(n).ok());
        if index.and_then(|i| self.actions.get(i)) != Some(action)
            || self.attempt != a.attempt_id
            || !matches!(game.state.pending, Pending::PayCosts { player } if player == a.item.controller)
            || game.state.entry_batch.is_some()
        {
            return false;
        }
        // A legal whole sequence can still include a tap that the ordinary
        // checker cannot certify from its prefix (e.g. an indivisible
        // multi-color choice). Never commit such a recommendation.
        if !self.basic {
            return game.visit_requested_actions(Some(action), |candidate| candidate == *action);
        }
        if game.state.mana_lots.is_some() && !game.mana_action_payable(action, &mut None) {
            return false;
        }
        let goal = game.funding_goal(a);
        game.tap_world(a, &goal)
            .proposed_tap(&goal, action)
            .is_some()
    }
}
