//! Private workspace interface for the independently compiled mana planner.
//! Borrow the current payment and validate one complete assignment.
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
    pub choose_bundle: units::ChooseBundle,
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

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub struct Search<'a, 'g> {
    pub(super) world: &'a FundingState<'g>,
    pub(super) modes: Option<&'a OnceCell<Vec<FundingMove>>>,
    pub(super) goal: &'a FundingGoal,
    pub(super) evidence: Option<u64>,
    pub(super) completion: &'a mut dyn FnMut(&FundingState<'g>) -> bool,
}

#[cfg(feature = "test-support")]
thread_local! {
    /// Count one concrete funding projection, at most one per allocation.
    pub static TEST_PAYMENT_PROJECTIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Purpose includes restrictions from the speculative world, never a
/// reference to a live, mutable mana pool.
pub struct Payment {
    purpose: mana_lots::Purpose,
    pub pool: [u128; 6],
    pub required: Mana,
    pub generic: u64,
}

impl<'g> Search<'_, 'g> {
    pub fn obligations_met(&self) -> bool {
        use crate::engine::auto_tap::limits;
        if limits::active() {
            limits::charge();
            if !limits::bounded_auto_resources(self.world.resources.iter().map(|r| r.object.zone))
                || self.world.has_contributions()
            {
                limits::hand_off();
            }
        }
        self.world.search_obligations(self.goal)
    }

    pub fn payment(&self) -> Payment {
        self.world.planner_payment(self.goal)
    }

    pub fn try_complete(&mut self, payment: &Payment) -> bool {
        self.world.can_finish(self.goal, self.evidence, payment) && (self.completion)(self.world)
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
            // A mana source may itself cost life. Recheck the chosen
            // Plot payment against the remaining life total.
            && self.required_plot_payment.is_none_or(|request| request.can_complete(self))
            && goal.activation_life_payable(self)
            && activation_counter_placement_payable(self, goal)
            && source_exile_payable(self, goal)
            && self.reserved_costs_payable(goal)
            && self.contributors.as_ref().is_none_or(|c| c.payable(self))
            && self
                .required_face_up
                .is_none_or(|object| !manifest::face_up_prohibited(self, object))
    }
}

/// Upper bounds after the engine has checked that the source inventory is
/// fixed. If insufficient, leave the additional mana to the player.
pub enum TapBounds {
    Filters {
        quantity: u128,
        free: [u128; 6],
        required: Mana,
        spell_total: u128,
        conversion_limit: u128,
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
