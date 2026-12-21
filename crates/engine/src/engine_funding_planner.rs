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

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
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

    /// For a rejection bound, even a one-time discount may be treated
    /// optimistically as renewable. Exact witnesses still need a prior use.
    pub fn free_filter(&self, step: &FundingMove) -> bool {
        step.ability.is_some_and(|slot| {
            step.grantor.is_none()
                && step.self_grant.is_none()
                && !step.has_pending_cost()
                && step.payment == [0; 6]
                && step
                    .borrowed
                    .map_or(self.world.resources[step.resource].object.card, |row| {
                        row.definition
                    })
                    .activations()
                    .get(usize::from(slot))
                    .is_some_and(FundingState::losing_filter)
        })
    }

    /// Only a listed, free, untagged output that leaves the rest of its
    /// source and the cost window unchanged can be repeated speculatively.
    pub fn renewable_color(&self, step: &FundingMove) -> Option<usize> {
        Self::renewable_in(self.world, step)
    }

    fn renewable_in(world: &FundingState<'_>, step: &FundingMove) -> Option<usize> {
        let slot = step.ability?;
        if step.grantor.is_some()
            || step.self_grant.is_some()
            || step.has_pending_cost()
            || step.mana_activation_life_increase != 0
            || step.payment != [0; 6]
        {
            return None;
        }
        let resource = &world.resources[step.resource];
        let card = if let Some(row) = step.borrowed {
            if !row.used || row.once_per_turn {
                return None;
            }
            row.definition
        } else {
            if resource.object.used_abilities & 1u64.checked_shl(u32::from(slot))? == 0 {
                return None;
            }
            resource.object.card
        };
        let ability = card.activation(slot);
        // An actual first activation must already have consumed a possible
        // first-artifact discount. The next listed price is then repeatable.
        if !FundingState::losing_filter(ability)
            || ability.guard != ActivationGuard::Always
            || ability.has_use_limit()
            || card.activation_put_counter(slot).is_some()
            || (world.kinds(resource) & 16 != 0 && !world.artifact_activated[world.actor.index()])
        {
            return None;
        }
        step.production.iter().position(|&v| v == 1)
    }

    pub fn try_renewable_payment(&mut self, moves: &[FundingMove], extra: Mana) -> bool {
        if !self.world.completed_mana_fits(extra, [0; 6]) {
            return false;
        }
        let mut funded = self.world.clone();
        let purpose = self.world.payment_purpose(self.goal);
        // An unrestricted snow producer covers every ordinary symbol as
        // well. A Treasure-only payment still needs that specific origin.
        let eligible = |step: &&FundingMove| step.quality.is_none_or(|q| q.eligible(purpose));
        let snow = |step: &&FundingMove| step.quality.is_some_and(|q| q.snow_source);
        for (color, amount) in extra.into_iter().enumerate() {
            if amount == 0 {
                continue;
            }
            let Some(step) = moves
                .iter()
                .filter(eligible)
                .filter(|m| self.renewable_color(m) == Some(color))
                .max_by_key(snow)
            else {
                return false;
            };
            // Preserve the exact producer, subtype and snow evidence in
            // the same lots that individual activations would populate.
            let mut production = [0; 6];
            production[color] = amount;
            funded.add_completed_mana(production, step.quality);
        }
        // Ordinary floating mana may cover the numeric total while
        // leaving some {S} symbols unpaid. Reserve fixed colors before
        // counting snow units, just as the actual payment domain does.
        let need = self.goal.snow_cost();
        if need > 0 {
            let payment = funded.planner_payment(self.goal);
            let mut missing = u128::from(need).saturating_sub(snow_supply(
                payment.pool,
                payment.required,
                &funded.lots,
                purpose,
            ));
            for step in moves.iter().filter(eligible).filter(snow) {
                if missing == 0 {
                    break;
                }
                let Some(color) = self.renewable_color(step) else {
                    continue;
                };
                let capacity = u128::from(u32::MAX).saturating_sub(funded.mana[color]);
                let amount = capacity.min(missing);
                if amount != 0 {
                    let mut production = [0; 6];
                    production[color] = amount as u32;
                    funded.add_completed_mana(production, step.quality);
                    missing -= amount;
                }
            }
            if missing != 0 {
                return false;
            }
        }
        if funded.mana == self.world.mana {
            return false;
        }
        let mut trial = Search {
            world: &funded,
            goal: self.goal,
            evidence: self.evidence,
            visited: self.visited,
            completion: self.completion,
        };
        trial.obligations_met() && trial.try_complete(&trial.payment())
    }

    /// Even allowing each renewable unit a full pool of its own cannot
    /// create snow, change who made the mana, or remove a prohibition.
    fn insufficient_alone(&self, moves: &[FundingMove]) -> bool {
        let mut world = self.world.clone();
        for step in moves
            .iter()
            .filter(|step| self.renewable_color(step).is_some())
        {
            let upper = step
                .production
                .map(|quantity| quantity.saturating_mul(u32::MAX));
            world.add_completed_mana(upper, step.quality);
        }
        !world.can_finish(self.goal, self.evidence, &world.planner_payment(self.goal))
    }

    /// When more free mana cannot complete the payment on its own, an
    /// independent zero-mana action can go first. Check *every* successor:
    /// for example, a sacrifice must not remove or reprice the free source.
    pub fn can_postpone_renewals(&self, moves: &[FundingMove]) -> bool {
        if self.world.has_contributions()
            || self.world.has_cost_rows()
            || !self.moves(true).is_empty()
            || !self.insufficient_alone(moves)
        {
            return false;
        }
        moves
            .iter()
            .filter(|step| self.renewable_color(step).is_none())
            .all(|step| {
                step.payment == [0; 6]
                    && step.external.as_ref().is_none_or(|e| e.exact)
                    && !self
                        .world
                        .visit_applied_for(step, Some(self.goal), &mut |next| {
                            let available = next.moves(self.goal);
                            moves.iter().any(|original| {
                                self.renewable_color(original).is_some()
                                    && !available.iter().any(|later| {
                                        original.quality == later.quality
                                            && original.production == later.production
                                            && Self::renewable_in(next, later).is_some()
                                    })
                            })
                        })
            })
    }

    /// Bound the amount a restricted payment can actually spend, separately
    /// from its colors. Five modes on one Treasure are still only one tap.
    /// Count floating lots and every possible producer, including printed
    /// abilities that might be restored after a sacrifice. Do not use this
    /// bound when payment could introduce a new source or a different grant.
    fn restricted_supply_shortfall(&self) -> bool {
        let world = self.world;
        let purpose = world.payment_purpose(self.goal);
        let treasure = purpose.treasure_only();
        let needed = if treasure {
            self.goal.mana_total()
        } else {
            u128::from(self.goal.snow_cost())
        };
        if needed == 0
            || !world.game.state.exile_links.is_empty()
            || !world.fixed_payment_inventory(|a| a.origin == ActivationOrigin::Battlefield)
            || world.mismatched_bound_source()
            || world.tap_mana_effects_upper(false) != ([0; 6], 1)
            || world
                .static_sources()
                .iter()
                .any(|&id| world.definition(id).granted_mana_template(None))
            || world.attachment_sources().iter().any(|&id| {
                world
                    .definition(id)
                    .static_ability_groups()
                    .iter()
                    .flat_map(|g| g.fragments)
                    .any(|f| {
                        matches!(f, StaticAbilityFragment::AttachedSnow)
                            || f.attachment_mana().is_some()
                    })
            })
        {
            return false;
        }
        // Allow every ordinary static tap grant to apply to every
        // eligible source. No tap can spend an already reserved {T}.
        let mut static_tap = 0u128;
        for production in world.potential_static_tap_mana() {
            world.production_upper(production).visit(|mana| {
                static_tap = static_tap.max(mana.into_iter().map(u128::from).sum());
                false
            });
        }
        let mut available = world
            .lots
            .iter()
            .filter(|lot| {
                if treasure {
                    lot.quality.treasure_source
                } else {
                    lot.quality.snow_source
                }
            })
            .flat_map(|lot| lot.amounts)
            .fold(0u128, u128::saturating_add);
        for resource in &world.resources {
            let id = resource.id;
            let object = &resource.object;
            let card = object.card;
            let eligible = if treasure {
                card.has_subtype("Treasure") || world.subtypes(id).has(card, "Treasure")
            } else {
                card.is_snow() || world.snow(id)
            };
            if !eligible {
                continue;
            }
            if !world.granted_mana_templates(id).is_empty()
                || world.mana_activation_life_increase(id) != 0
            {
                return false;
            }
            let mut quantity =
                u128::from(world.kinds(resource) & 2 != 0 || card.mana_color().is_some());
            for ability in card.activations() {
                let Some(production) = ability.mana_production() else {
                    continue;
                };
                if !ability.cost.tap || ability.origin != ActivationOrigin::Battlefield {
                    return false;
                }
                world.production_upper(production).visit(|mana| {
                    quantity = quantity.max(mana.into_iter().map(u128::from).sum());
                    false
                });
            }
            if object.zone == Zone::Battlefield
                && !object.tapped
                && !self.goal.reserves_source_tap(world.reference(id))
            {
                available = available.saturating_add(quantity.max(static_tap));
            }
        }
        available < needed
    }

    /// For a fixed inventory grant even dormant and unaffordable taps every
    /// output for free. The generous pool can still prove a shortage before
    /// opening nested payment windows.
    pub fn renewable_shortfall(&self, moves: &[FundingMove]) -> bool {
        if self.world.has_contributions() || self.world.has_cost_rows() {
            return false;
        }
        if self.restricted_supply_shortfall() {
            return true;
        }
        if moves
            .iter()
            .all(|step| self.renewable_color(step).is_some())
            && self.moves(true).is_empty()
        {
            return self.insufficient_alone(moves);
        }
        let mut world = self.world.clone();
        if !self.world.fixed_payment_inventory(|a| {
            FundingState::tap_or_filter(a)
                || (FundingState::tap_mana_cost(a, false)
                    && matches!(
                        a.program,
                        [
                            Instruction::AddMana(_),
                            Instruction::GainLife(PlayerSet::Controller, _)
                        ]
                    ))
        }) || self.world.life_replacement_possible
            || self.world.tap_mana_effects_upper(false) != ([0; 6], 1)
            || self.world.potential_static_tap_mana().next().is_some()
            || self.world.mismatched_bound_source()
        {
            return false;
        }
        for resource in &self.world.resources {
            let object = &resource.object;
            let id = resource.id;
            if object.zone != Zone::Battlefield || object.controller != self.goal.actor {
                continue;
            }
            if !self.world.granted_mana(id).is_empty()
                || !self.world.granted_mana_templates(id).is_empty()
                || self.world.mana_activation_life_increase(id) != 0
            {
                return false;
            }
            let quality = Some(mana_lots::Quality::ORDINARY.with_producer(self.world, id));
            if !object.tapped
                && let Some(color) = self.world.intrinsic_mana_color(id)
            {
                let mut output = [0; 6];
                output[color] = 1;
                world.add_completed_mana(output, quality);
            }
            for ability in object.card.activations() {
                let Some(production) = ability.mana_production() else {
                    continue;
                };
                if ability.cost.tap && object.tapped {
                    continue;
                }
                self.world.production_upper(production).visit(|mana| {
                    let upper = if ability.cost.tap {
                        mana
                    } else {
                        mana.map(|n| n.saturating_mul(u32::MAX))
                    };
                    world.add_completed_mana(upper, quality);
                    false
                });
            }
        }
        // Taps, including the permitted life gain without replacements,
        // cannot remove a static prohibition.
        // Keep sacrifices, borrowed abilities and temporary type changes
        // on the full path, where a source may leave before the cost is paid.
        if !self.world.reserved_costs_payable(self.goal)
            && self
                .world
                .roles()
                .is_none_or(|r| r.animations.is_empty() && r.live_static.is_empty())
            && !self.world.has_ability_removal()
        {
            return true;
        }
        let payment = world.planner_payment(self.goal);
        let cost = cast_origins::PaymentRequirements {
            required: payment.required,
            generic: payment.generic,
        };
        let snow = self.goal.snow_cost();
        !snow_payable(
            payment.pool,
            cost.required,
            cost.generic,
            snow,
            &world.lots,
            payment.purpose,
        ) || !mana_requirements_payable(
            &world,
            self.goal.actor,
            payment.purpose,
            payment.pool,
            &world.lots,
            cost,
            (self.goal.required, snow),
        )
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
            || (!crate::engine::auto_tap::limits::active() && self.pending_filter_deficit(None))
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
