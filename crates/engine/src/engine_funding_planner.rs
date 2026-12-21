//! Private workspace interface for the independently compiled mana planner.
//! A search borrows a single speculative world. The planner can try a move,
//! but only the engine constructs its successor and checks the continuation.
use super::*;

#[path = "engine_funding_units.rs"]
pub mod units;

unsafe extern "Rust" {
    #[link_name = "__rustmage_funding_v1_0_1_0"]
    static LINKED_PLANNER: Planner;
}

pub(in crate::engine) fn linked_planner() -> &'static Planner {
    // SAFETY: the assembly supplies a single immutable static using the
    // identical Planner type from this exact-version engine dependency.
    unsafe { &LINKED_PLANNER }
}

pub type VisitPayments = fn([u128; 6], Mana, u64, &mut dyn FnMut([u64; 6]) -> bool) -> bool;

/// Linked once by the top-level assembly, using the same exact-version
/// Rust types on both sides. No per-game registration or mutable dispatch.
pub struct Planner {
    pub auto_tap: auto_tap::Solve,
    pub reachable: fn(Search<'_, '_>) -> bool,
    pub visit_payments: VisitPayments,
    pub convoke_payable: fn([u128; 6], Mana, u32, &[u64; 32]) -> bool,
    pub joint_colors_possible: fn(Mana, u8, [u128; 6], &[u128; 64]) -> bool,
    pub paired_taps: fn(u128, u128) -> u128,
    pub tap_deficit: fn(&TapBounds) -> bool,
}

/// Only mana quantities, source preferences and output indices cross this boundary.
/// The engine keeps the corresponding actions and validates the chosen sequence.
pub mod auto_tap {
    use super::{Mana, ManaCost};
    pub type Solve = fn(
        ManaCost,
        Pools,
        &[Source],
        Option<ManaCost>,
        &[ManaCost],
        SpendBonus,
    ) -> Option<Solution>;

    #[derive(Clone, Copy, Debug)]
    pub struct Mode {
        pub mana: Mana,
        pub pain: bool,
        pub sacrifice: bool,
    }

    #[derive(Clone, Debug)]
    pub struct Source {
        pub modes: Vec<Mode>,
        pub creature: bool,
        pub variable: bool,
        pub treasure: bool,
        /// Every offered mode can generate mana usable for a different purpose.
        pub followup_eligible: bool,
    }

    #[derive(Clone, Copy, Debug, Default)]
    pub struct Pools {
        pub eligible: Mana,
        pub treasure: Mana,
        pub followup: Mana,
    }

    #[derive(Clone, Copy, Debug, Default)]
    pub struct SpendBonus {
        /// Rewards each additional distinct color up to this many.
        pub distinct_colors: u8,
        /// Rewards spending at least one unit of Treasure-origin mana.
        pub treasure: bool,
    }

    #[derive(Debug, PartialEq, Eq)]
    pub struct Solution {
        pub taps: Vec<(usize, usize)>,
        pub payment: Mana,
        pub prefer_treasure: bool,
    }
}

pub struct Search<'a, 'g> {
    pub(super) world: &'a FundingState<'g>,
    pub(super) goal: &'a FundingGoal,
    pub(super) evidence: Option<u64>,
    pub(super) visited: &'a mut HashSet<FundingKey>,
    pub(super) completion: &'a mut dyn FnMut(&FundingState<'g>) -> bool,
}

#[cfg(feature = "test-support")]
thread_local! {
    /// Count each expanded funding state once, before its first batch of moves.
    pub static TEST_FUNDING_EXPANSIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub static TEST_GRANT_REUSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Purpose includes restrictions from the speculative world, never a
/// reference to a live, mutable mana pool.
pub struct Payment {
    purpose: mana_lots::Purpose,
    pub pool: [u128; 6],
    pub required: Mana,
    pub generic: u64,
}

impl Payment {
    pub fn eligible_output(&self, step: &FundingMove) -> Option<Mana> {
        step.quality
            .is_none_or(|q| q.eligible(self.purpose))
            .then_some(step.production)
    }
}

impl<'g> Search<'_, 'g> {
    pub fn obligations_met(&self) -> bool {
        use crate::engine::auto_tap::limits;
        if limits::active() {
            limits::charge();
            if self.world.resources.len() > limits::MAX_INTERACTIONS
                || self.world.has_contributions()
            {
                limits::hand_off();
            }
        }
        self.world.search_obligations(self.goal)
    }

    /// The policy can use an ordinary one-pass allocation as a witness.
    /// Exploring alternative counts or successors requires a manual decision.
    pub fn require_manual_search(&self) {
        if crate::engine::auto_tap::limits::active() {
            crate::engine::auto_tap::limits::hand_off();
        }
    }

    /// A scoped continuation memo replaces ordinary cycle detection where safe.
    /// Return None if this node needs the ordinary visited set.
    pub fn record_continuation(&self) -> Option<bool> {
        // The single-witness path has no alternate search states to merge.
        if crate::engine::auto_tap::limits::active() {
            return None;
        }
        let memo = self.world.continuation_memo.as_ref()?;
        if !self.world.continuation_memo_safe() {
            return None;
        }
        let depth = self
            .world
            .continuation
            .as_ref()
            .map_or(0, |c| c.outer.len());
        let key = self.world.key(self.goal);
        // End the interior borrow before the continuation can re-enter.
        Some(memo.visited.borrow_mut().insert((depth, key)))
    }

    pub fn payment(&self) -> Payment {
        self.world.planner_payment(self.goal)
    }

    pub fn try_complete(&mut self, payment: &Payment) -> bool {
        self.world.can_finish(self.goal, self.evidence, payment) && (self.completion)(self.world)
    }

    pub fn can_expand(&self) -> bool {
        crate::engine::auto_tap::limits::active() || self.world.may_reach(self.goal, self.evidence)
    }

    pub fn record_visit(&mut self) -> bool {
        self.visited.insert(self.world.key(self.goal))
    }

    pub fn moves(&self, deferred: bool) -> Vec<FundingMove> {
        if deferred {
            self.world.deferred_moves(self.goal)
        } else {
            #[cfg(feature = "test-support")]
            TEST_FUNDING_EXPANSIONS.set(TEST_FUNDING_EXPANSIONS.get() + 1);
            self.world.moves(self.goal)
        }
    }

    pub fn visit(&mut self, step: &FundingMove, search: fn(Search<'_, 'g>) -> bool) -> bool {
        self.world
            .visit_applied_for(step, Some(self.goal), &mut |next| {
                search(Search {
                    world: next,
                    goal: self.goal,
                    evidence: self.evidence,
                    visited: self.visited,
                    completion: self.completion,
                })
            })
    }
}

impl FundingState<'_> {
    pub(super) fn planner_payment(&self, goal: &FundingGoal) -> Payment {
        let purpose = self.payment_purpose(goal);
        let adjusted = cast_origins::payment_goal(self, goal, purpose);
        let pool = mana_lots::available(self.mana, &self.lots, purpose);
        Payment {
            purpose,
            pool,
            required: adjusted.required,
            generic: adjusted.generic,
        }
    }

    pub(super) fn search_obligations(&self, goal: &FundingGoal) -> bool {
        if self.required_face_up.is_some_and(|object| {
            self.reference(object.card) != object
                || self.object(object.card).zone != Zone::Battlefield
                || self.object(object.card).controller != goal.actor
        }) {
            return false;
        }
        if !self.obligations(goal) {
            return false;
        }
        if self.additional_cost_deficit()
            || self.fixed_origin_counter_deficit()
            || self.fixed_escape_card_deficit()
            || self.pending_filter_deficit(None)
        {
            return false;
        }
        !self.pure_tap_teamwork_deficit(goal)
    }
    pub(super) fn can_finish(
        &self,
        goal: &FundingGoal,
        evidence: Option<u64>,
        payment: &Payment,
    ) -> bool {
        let purpose = payment.purpose;
        let pool = payment.pool;
        let adjusted = cast_origins::PaymentRequirements {
            required: payment.required,
            generic: payment.generic,
        };
        (if self.has_ordered_convoke() {
            true
        } else if self.has_contributions() {
            convoke::payable_in(
                self,
                goal.actor,
                purpose,
                pool,
                &self.lots,
                goal.required,
                goal.generic,
                &self.convoke_masks(),
            )
        } else {
            mana_requirements_payable(
                self,
                goal.actor,
                purpose,
                pool,
                &self.lots,
                adjusted,
                (goal.required, goal.snow_cost()),
            )
        }) && evidence.is_none_or(|n| self.evidence_value() >= u128::from(n))
            && snow_payable(
                pool,
                adjusted.required,
                adjusted.generic,
                goal.snow_cost(),
                &self.lots,
                purpose,
            )
            && goal.activation_life_payable(self)
            && activation_counter_placement_payable(self, goal)
            && source_exile_payable(self, goal)
            && goal.reserve.is_none_or(|(reference, spec)| {
                spec.kind.craft_materials().is_none()
                    || !ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                        self,
                        reference.card,
                    )
            })
            && self.reserved_costs_payable(goal)
            && self.contributors.as_ref().is_none_or(|c| c.payable(self))
            && self
                .required_face_up
                .is_none_or(|object| !manifest::face_up_prohibited(self, object))
    }
    fn may_reach(&self, goal: &FundingGoal, evidence: Option<u64>) -> bool {
        evidence.is_none_or(|n| self.may_collect_evidence(n)) && self.optimistic(goal)
    }
    pub(super) fn may_collect_evidence(&self, n: u64) -> bool {
        let mut upper = self.evidence_value();
        for r in &self.resources {
            if upper >= u128::from(n) {
                return true;
            }
            if r.object.zone == Zone::Hand
                && r.object.owner == self.actor
                && self.mana_activations(r.id).any(|(_, a, ..)| a.cost.discard)
            {
                upper += u128::from(r.object.card.front_face().fixed_mana_value());
                continue;
            }
            if r.object.controller != self.actor || r.object.zone != Zone::Battlefield {
                continue;
            }
            let mut sacrifices_self = false;
            for (_, ability, ..) in self.mana_activations(r.id) {
                if ability.cost.tap && r.object.tapped {
                    continue;
                }
                // The sacrificed card may be a different permanent. Let
                // the exact search choose it and check its destination.
                if ability.cost.additional.is_some_and(|cost| {
                    matches!(
                        cost.kind.payment_kind(),
                        EffectChoiceKind::Sacrifice | EffectChoiceKind::Forage
                    )
                }) {
                    return true;
                }
                sacrifices_self |= ability.cost.sacrifice;
            }
            if !r.object.is_token()
                && (sacrifices_self
                    || (!r.object.tapped
                        && self.granted_mana(r.id).iter().any(|grant| grant.sacrifice)))
            {
                // Evidence uses the physical card that arrives in the
                // graveyard, including after a face-down or copy effect.
                let object = self.reference(r.id);
                let physical = self
                    .projected_face_down_physical(object)
                    .or_else(|| {
                        self.temporary_copy_rows_state()
                            .as_ref()?
                            .iter()
                            .find(|row| row.object == object)
                            .map(|row| row.physical_card)
                    })
                    .unwrap_or(r.object.card);
                upper += u128::from(physical.front_face().fixed_mana_value());
            }
        }
        upper += self
            .active_melds()
            .flat_map(|row| row.entry.front_cards)
            .map(|card| u128::from(card.fixed_mana_value()))
            .chain(
                self.active_merges()
                    .flat_map(|row| row.components.iter())
                    .filter(|part| !part.token)
                    .map(|part| u128::from(part.card.fixed_mana_value())),
            )
            .sum::<u128>();
        upper >= u128::from(n)
    }
}

/// Upper bounds after the engine has checked that the source inventory is
/// fixed. A negative result from the planner still requires exact search.
pub enum TapBounds {
    Filters {
        quantity: u128,
        free: [u128; 6],
        required: Mana,
        spell_total: u128,
        filter_taps: u128,
        committed_inputs: u128,
    },
    Ordinary {
        quantity: u128,
        colors: [u128; 6],
        required: Mana,
        generic: u64,
        ignore_colors: bool,
        creatures: usize,
        convoke: bool,
        group_minimum: usize,
        group_quantity: u128,
        group_colors: [u128; 6],
        tap_cap: u64,
        contributors: u64,
        nonproducers: u64,
    },
}
