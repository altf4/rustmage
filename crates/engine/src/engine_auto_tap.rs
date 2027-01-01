//! Optional caller policy for one locked spell or activation. The action menu never invokes it.
use super::ability_world::CharacteristicWorld;
use super::funding::planner::auto_tap::{Mode, Pools, Source, SpendBonus};
use super::*;
use crate::cards::CastFilter;
use std::borrow::Cow;
use std::collections::HashMap;
#[path = "engine_auto_tap_followup.rs"]
mod followup;
#[path = "engine_auto_tap_limits.rs"]
pub(super) mod limits;
pub use followup::AutoTapFollowUp;

#[cfg(feature = "test-support")]
thread_local! {
    static INVENTORY_COUNTS: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
    pub(super) static PROJECTIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Caller preferences apply to this request only. Source identities include their incarnation.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AutoTapOptions {
    pub protected_sources: Vec<ObjectRef>,
    pub follow_up: Option<ManaCost>,
    /// An observed source and normal spell or printed battlefield activation to hold available.
    pub follow_up_action: Option<AutoTapFollowUp>,
    pub allow_treasure: bool,
    pub allow_life_payment: bool,
    /// Prefer spending up to this many distinct colors on this spell or ability.
    pub prefer_distinct_colors: u8,
}

impl Default for AutoTapOptions {
    fn default() -> Self {
        Self {
            protected_sources: Vec::new(),
            follow_up: None,
            follow_up_action: None,
            allow_treasure: true,
            allow_life_payment: false,
            prefer_distinct_colors: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AutoTapStatus {
    Completed,
    Paid,
    NeedsDecision,
    InsufficientSupportedMana,
}

/// A successful preview and its execution at the same revision have the same primitive trace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AutoTapResult {
    pub status: AutoTapStatus,
    pub attempt_id: u64,
    /// Revision at the start of planning, before any returned primitive.
    pub revision: u64,
    pub actions: Vec<Action>,
    pub payment: Option<Mana>,
}

impl AutoTapResult {
    fn new(attempt_id: u64, revision: u64) -> Self {
        Self {
            status: AutoTapStatus::NeedsDecision,
            attempt_id,
            revision,
            actions: Vec::new(),
            payment: None,
        }
    }
}

/// Only immutable costs and public resource data enter the assignment algorithm.
/// Keep the action for each mode in the same order as its solver input.
#[derive(Default)]
struct TapInputs {
    sources: Vec<Source>,
    actions: Vec<Vec<Action>>,
    followups: Vec<ManaCost>,
}

// The automated trace requires a stable output before executing each choice.
pub(super) fn deterministic_output(recipe: ManaProduction) -> bool {
    matches!(
        recipe.base(),
        ManaProduction::Fixed(_)
            | ManaProduction::Choice { .. }
            | ManaProduction::ChosenColor(_)
            | ManaProduction::CommanderIdentity
            | ManaProduction::CountSubtype { .. }
            // Source counters are local to this incarnation. Ordinary mana
            // costs cannot move them, and sacrifice uses the departing count.
            | ManaProduction::ChoiceStat {
                amount: &StatValue::SourceCounters(_),
                ..
            }
    )
}

impl Game {
    #[cfg(feature = "test-support")]
    pub fn take_auto_tap_inventory_counts() -> (usize, usize) {
        INVENTORY_COUNTS.with(|counts| counts.replace((0, 0)))
    }

    #[cfg(feature = "test-support")]
    pub fn take_auto_tap_projection_count() -> usize {
        PROJECTIONS.replace(0)
    }

    /// Most continuous effects never change a mana ability or its cost. Remove those
    /// providers from the index consulted during pricing; the real game still validates
    /// each selected action. Only cheap, unconditional source guards are priced against
    /// this narrower index. A dense, interacting layer state is left to manual payment.
    fn auto_tap_inventory_world(&self, payer: Player, direct: bool) -> Option<Cow<'_, Game>> {
        use crate::cards::StaticAbilityFragment as F;
        let state = &self.state;
        if state.roles.as_ref().is_some_and(|r| {
            !r.resolved_ability_modifications.is_empty()
                || !r.ability_removal_sources.is_empty()
                || !r.source_linked_effects.is_empty()
        }) {
            return None;
        }
        let mut interacting = Vec::new();
        for &id in &state.static_sources {
            let object = &state.objects[id as usize];
            if !matches!(object.zone, Zone::Battlefield | Zone::Command)
                || self.is_face_down(self.object_ref(id))
            {
                continue;
            }
            let groups = object.card.static_ability_groups();
            let price_neutral = !groups.is_empty()
                && groups.iter().all(|group| {
                    group.fragments.iter().all(|fragment| match fragment {
                        // A chosen type can affect a subtype-counting source only
                        // on the payer's own board.
                        F::ChosenBasicLandType => object.controller != payer,
                        // Starting the engine happens on entry. Max speed can grant
                        // this permanent an unrelated activated ability. Exclude the
                        // provider from pricing only when the grant is not a mana ability.
                        F::SourceMaxSpeedActivation(slot) => object
                            .card
                            .activations()
                            .get(usize::from(*slot))
                            .is_some_and(|ability| ability.mana_production().is_none()),
                        F::StartYourEngines
                        | F::DeathBaronLord
                        | F::ScalingModifier(..)
                        | F::ControlledLegendaryCreatureBonus(_)
                        | F::OtherControlledLegendaryCreatureBonus(_)
                        | F::OtherControlledColorlessCreatureBonus(_)
                        | F::ControlledMulticoloredCreatureBonus { .. }
                        | F::ControlledCreatureBonusPerSubtype { .. }
                        | F::CreatureGroupBonus { .. }
                        | F::CreatureGroupScaling { .. }
                        | F::CreatureGroupRecipientScaling { .. } => true,
                        _ => false,
                    })
                });
            if !price_neutral {
                interacting.push(id);
                if interacting.len() > limits::MAX_PROVIDERS {
                    return None;
                }
            }
        }
        // A provider's timestamp is consulted during layer evaluation.
        // On a crowded price-neutral board none of those providers are
        // used for inventory. Do not retain their whole timestamp index.
        let crowded = state
            .roles
            .as_ref()
            .is_some_and(|r| r.ability_timestamps.len() > limits::MAX_INTERACTIONS);
        if crowded && (!interacting.is_empty() || !state.attachment_sources.is_empty()) {
            return None;
        }
        let world = if !crowded && interacting.len() == state.static_sources.len() {
            Cow::Borrowed(self)
        } else {
            let mut world = self.clone();
            world.state.static_sources = interacting.into();
            if crowded && let Some(roles) = &mut world.state.roles {
                roles.ability_timestamps.clear();
            }
            Cow::Owned(world)
        };
        // The payer may already have chosen a type for Multiversal Passage.
        // On a bounded board keep the land in the index and read its live
        // grant. Do not restore printed abilities or suppress any layer.
        // Larger inventories still require the ordinary layer-free path.
        let removal = if direct {
            world
                .as_ref()
                .has_ability_removal_except_chosen_land_types()
        } else {
            world.as_ref().has_ability_removal()
        };
        (!removal && !ability_evaluation::has_other_ability_effects(world.as_ref()))
            .then_some(world)
    }

    /// Positive values indicate a recognized benefit, negative values an immediate
    /// loss from its compulsory draw or life payment. Use the public number of cards
    /// in the library, including every applicable live observer.
    fn auto_tap_treasure_preference(
        &self,
        a: &Announcement,
        reserved_life: i128,
        known_printed: bool,
    ) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        if a.item.kind != StackKind::Spell {
            return Ordering::Equal;
        }
        let payer = a.item.controller;
        // The automatic window excludes face-down battlefield objects.
        let count = self
            .state
            .cast_sources
            .iter()
            .filter(|&&id| {
                let object = &self.state.objects[id as usize];
                object.zone == Zone::Battlefield
                    && object.controller == payer
                    && !self.is_face_down(self.object_ref(id))
                    && object.card.triggers().iter().any(|t| {
                        matches!(
                            t.condition,
                            TriggerCondition::TreasureManaSpent(&TriggerCondition::SpellCast {
                                relation: CastRelation::You,
                                filter: CastFilter::Any,
                                ordinal: None
                            })
                        ) && matches!(
                            t.program,
                            [
                                Instruction::Draw(PlayerSet::Controller, AmountValue::Fixed(1)),
                                Instruction::LoseLife(PlayerSet::Controller, AmountValue::Fixed(1))
                            ]
                        )
                    })
            })
            .count();
        if count == 0 {
            Ordering::Equal
        } else if self.state.players[payer.index()].life <= reserved_life + count as i128
            || self.state.players[payer.index()].library.len() < count
        {
            Ordering::Less
        } else if known_printed {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    }

    fn auto_tap_obligations<'a>(
        &'a self,
        current: &'a Announcement,
    ) -> impl Iterator<Item = &'a Announcement> {
        std::iter::once(current).chain(
            self.state
                .mana_announcement_stack
                .iter()
                .flat_map(|frames| frames.iter())
                .map(|frame| &frame.announcement)
                .filter(|a| a.item.controller == current.item.controller),
        )
    }

    fn auto_tap_inputs(
        &self,
        a: &Announcement,
        purpose: mana_lots::Purpose,
        options: &AutoTapOptions,
        avoid_treasure: bool,
        reserved_life: i128,
    ) -> TapInputs {
        let payer = a.item.controller;
        let mut inputs = TapInputs::default();
        let allow_life =
            options.allow_life_payment && ordinary_mana::life_costs_simple(self, payer);
        // One slot per live ID. Duplicate and stale caller hints do not
        // affect the cost of looking up each source.
        let mut reserved = legality_work::table(false, self.state.objects.len());
        let mut reserve = |object: ObjectRef| {
            if let Some(slot) = reserved.get_mut(object.card as usize)
                && self.object_ref(object.card) == object
            {
                *slot = true;
            }
        };
        options
            .protected_sources
            .iter()
            .copied()
            .for_each(&mut reserve);
        for frame in self.auto_tap_obligations(a) {
            frame.visit_declared_cost_objects(&mut reserve);
            if let Some(object) = frame.item.attached_activation_tap_cost() {
                reserve(object);
            }
            if let Some(source) = frame.item.source
                && let StackKind::ActivatedAbility { ability } = frame.item.kind
                && !frame.activation_cost_route.replaces_printed_cost()
                && source.card.activation(ability).cost.tap
            {
                reserve(source.object);
            }
        }
        let open = !self.cast_costs_mana_paid();
        // Printed and granted versions of the same subtype-counting
        // recipe inspect the same payer's battlefield. Count it only once.
        let mut subtype_yields = HashMap::new();
        let mut output = |recipe: ManaProduction, id| match recipe.base() {
            ManaProduction::CountSubtype { color, subtype } => {
                *subtype_yields.entry((color, subtype)).or_insert_with(|| {
                    limits::charge();
                    recipe.in_world(self, id)
                })
            }
            _ => recipe.in_world(self, id),
        };
        for (index, object) in self.state.objects.iter().enumerate() {
            let id = index as CardId;
            if object.zone == Zone::Hand
                && object.owner == payer
                && !object.card.is_land()
                && a.item
                    .source
                    .is_none_or(|source| source.object != self.object_ref(id))
            {
                let (colored, generic) = object.card.cost();
                inputs.followups.push(ManaCost { colored, generic });
            }
            if object.zone != Zone::Battlefield
                || object.controller != payer
                || object.phased_out_under.is_some()
                || self.is_face_down(self.object_ref(id))
            {
                continue;
            }
            if !open
                || reserved[index]
                || object.tapped
                    && !object
                        .card
                        .activations()
                        .iter()
                        .any(|a| (a.cost.sacrifice || a.cost.life != 0) && !a.cost.tap)
            {
                continue;
            }
            #[cfg(feature = "test-support")]
            INVENTORY_COUNTS.with(|counts| {
                let (ready, interacting) = counts.get();
                counts.set((
                    ready + 1,
                    interacting
                        + usize::from(
                            !self.state.static_sources.is_empty()
                                || !self.state.attachment_sources.is_empty(),
                        ),
                ));
            });
            let creature = self.is_creature(id);
            let tap_ready = !object.tapped
                && (!creature
                    || !object.summoning_sick
                    || self.activation_keywords(id).contains(Keywords::HASTE));
            let extra_life = i128::from(self.mana_activation_life_increase(id));
            let life_available = self.state.players[payer.index()].life - reserved_life;
            if (extra_life != 0 && (!allow_life || life_available <= extra_life))
                || self.named_activation_generic_increase(id) != 0
                || self.activation_prohibited(payer, id)
            {
                continue;
            }
            let treasure = self.subtypes(id).has(object.card, "Treasure");
            if treasure && avoid_treasure {
                continue;
            }
            let may_sacrifice =
                || (!treasure || options.allow_treasure) && !self.sacrifice_prohibited(id);
            let mut source = Source {
                modes: Vec::new(),
                creature,
                variable: false,
                treasure,
                followup_eligible: true,
            };
            let mut actions = Vec::new();
            if tap_ready
                && !purpose.treasure_only()
                && let Some(color) = self.intrinsic_mana_color(id)
                && ability_world::CharacteristicWorld::printed_mana_abilities_available(self, id)
            {
                let mut mana = [0; 6];
                mana[color] = 1;
                source.modes.push(Mode {
                    mana,
                    pain: extra_life != 0,
                    sacrifice: false,
                });
                actions.push(if extra_life == 0 {
                    Action::TapMana { card: id }
                } else {
                    Action::ActivateMana {
                        card: id,
                        ability: Card::intrinsic_mana_activation_index(color),
                        payment: [0; 6],
                        counter_payment: Counters::default(),
                        production: mana,
                    }
                });
            }
            // These grants include additional basic land types on duals and triomes.
            for grant in self.granted_mana(id) {
                if !tap_ready
                    || extra_life != 0
                    || !deterministic_output(grant.production)
                    || grant.sacrifice && !may_sacrifice()
                {
                    continue;
                }
                if let Some(quality) = self.mana_quality(grant.production, id) {
                    if !quality.eligible(purpose)
                        || quality.restriction == ManaRestrictionView::Nongeneric
                    {
                        continue;
                    }
                    source.followup_eligible &=
                        quality.restriction == ManaRestrictionView::Unrestricted;
                }
                // A source with a free tap is reusable. Keep its free ability in preference to
                // a granted self-sacrifice with an otherwise identical output.
                source.variable |=
                    matches!(grant.production.base(), ManaProduction::CountSubtype { .. });
                output(grant.production, id).visit(|mana| {
                    if mana != [0; 6] {
                        source.modes.push(Mode {
                            mana,
                            pain: false,
                            sacrifice: grant.sacrifice,
                        });
                        actions.push(Action::TapGrantedMana {
                            card: id,
                            grantor: grant.source,
                            production: mana,
                        });
                    }
                    false
                });
            }
            for (index, ability) in object.card.activations().iter().enumerate() {
                let index = index as u16;
                let cost = ability.cost;
                if ability.origin != ActivationOrigin::Battlefield
                    || object.card.activation_is_template(index)
                {
                    continue;
                }
                let [Instruction::AddMana(recipe)] = ability.program else {
                    // Keep ordinary visible utility activations in the follow-up cost sketches.
                    if !ability.sorcery
                        && ability.guard == crate::cards::ActivationGuard::Always
                        && !ability.has_use_limit()
                        && !ability.has_x_cost()
                        && !cost.sacrifice
                        && !cost.exile_self
                        && !cost.discard
                        && cost.additional.is_none()
                        && cost.life == 0
                        && cost.remove.is_none()
                        && cost.loyalty.is_none()
                        && (cost.generic != 0 || cost.colored != [0; 6])
                        && !cost.tap
                    {
                        inputs.followups.push(ManaCost {
                            colored: cost.colored,
                            generic: cost.generic,
                        });
                    }
                    continue;
                };
                // A threshold on the very same counters is stable too.
                // activation_cost_available below checks the current amount.
                if ability.guard != crate::cards::ActivationGuard::Always
                    && !matches!(
                        (ability.guard, recipe.base()),
                        (crate::cards::ActivationGuard::SourceCounterAtLeast { kind, .. },
                            ManaProduction::ChoiceStat { amount: &StatValue::SourceCounters(counted), .. })
                            if kind == counted
                    )
                {
                    continue;
                }
                if !ordinary_mana::activation(object.card, index, ability)
                    || (cost.life != 0
                        && (!allow_life || life_available <= extra_life + i128::from(cost.life)))
                    || !deterministic_output(*recipe)
                    || cost.tap && !tap_ready
                    || cost.sacrifice && !may_sacrifice()
                    || !self.activation_cost_available(
                        id,
                        ability,
                        usize::from(index),
                        payer,
                        false,
                    )
                {
                    continue;
                }
                if let Some(quality) = self.mana_quality(*recipe, id) {
                    if !quality.eligible(purpose)
                        || quality.restriction == ManaRestrictionView::Nongeneric
                    {
                        continue;
                    }
                    source.followup_eligible &=
                        quality.restriction == ManaRestrictionView::Unrestricted;
                }
                source.variable |= matches!(recipe.base(), ManaProduction::CountSubtype { .. });
                output(*recipe, id).visit(|mana| {
                    let pain = cost.life != 0 || extra_life != 0;
                    if mana != [0; 6] {
                        source.modes.push(Mode {
                            mana,
                            pain,
                            sacrifice: cost.sacrifice,
                        });
                        actions.push(Action::ActivateMana {
                            card: id,
                            ability: index,
                            payment: [0; 6],
                            counter_payment: Counters::default(),
                            production: mana,
                        });
                    }
                    false
                });
            }
            if !source.modes.is_empty() {
                inputs.sources.push(source);
                inputs.actions.push(actions);
            }
        }
        inputs
    }
}
impl Game {
    /// Preview a payment without changing the live game or its revision.
    pub fn plan_mana_payment(
        &self,
        actor: Player,
        revision: u64,
        attempt_id: u64,
        options: &AutoTapOptions,
    ) -> Result<AutoTapResult, Error> {
        self.auto_tap_branch(actor, revision, attempt_id, options, &mut |_, _| {})
            .map(|(result, _)| result)
    }

    /// Commit exactly one validated payment, retaining the normal per-action revisions and receipts.
    pub fn auto_pay_mana(
        &mut self,
        actor: Player,
        revision: u64,
        attempt_id: u64,
        options: &AutoTapOptions,
    ) -> Result<AutoTapResult, Error> {
        self.auto_pay_mana_with_limit(actor, revision, attempt_id, options, usize::MAX)
    }

    /// Reject an otherwise successful payment if its exact primitive trace exceeds the budget.
    pub fn auto_pay_mana_with_limit(
        &mut self,
        actor: Player,
        revision: u64,
        attempt_id: u64,
        options: &AutoTapOptions,
        max_steps: usize,
    ) -> Result<AutoTapResult, Error> {
        let (result, branch) =
            self.auto_tap_branch(actor, revision, attempt_id, options, &mut |_, _| {})?;
        if result.actions.len() > max_steps {
            return Err(Error::StepLimitExceeded);
        }
        if let Some(branch) = branch {
            *self = branch;
        }
        Ok(result)
    }

    pub(super) fn auto_tap_branch(
        &self,
        actor: Player,
        revision: u64,
        attempt_id: u64,
        options: &AutoTapOptions,
        before_action: &mut dyn FnMut(&Game, &Action),
    ) -> Result<(AutoTapResult, Option<Game>), Error> {
        // Source queries can encounter the same recoverable numeric limits as a raw action.
        // Planning never owns the live state; expose any such failure through the ordinary API.
        transaction::attempt(|| {
            self.check_work(|| {
                limits::bounded(|| {
                    self.build_auto_tap_branch(actor, revision, attempt_id, options, before_action)
                })
            })
            .flatten()
            .unwrap_or_else(|| Ok((AutoTapResult::new(attempt_id, revision), None)))
        })?
    }

    fn build_auto_tap_branch(
        &self,
        actor: Player,
        revision: u64,
        attempt_id: u64,
        options: &AutoTapOptions,
        before_action: &mut dyn FnMut(&Game, &Action),
    ) -> Result<(AutoTapResult, Option<Game>), Error> {
        if self.revision() != revision {
            return Err(Error::StaleRevision);
        }
        if self.actor() != Some(actor) {
            return Err(if self.state.outcome.is_some() {
                Error::GameOver
            } else {
                Error::WrongActor
            });
        }
        let attempt = self
            .attempt_view(actor)
            .filter(|a| a.attempt_id == attempt_id && attempt_id != 0)
            .ok_or(Error::StaleRevision)?;
        if options.prefer_distinct_colors > 5 {
            return Err(Error::IllegalAction);
        }
        let mut result = AutoTapResult::new(attempt_id, revision);
        // This rules engine propagates private-branch handoffs through
        // callbacks with unwind signals. Never enter it if that would abort
        // the host process instead of returning the decision to the payer.
        if cfg!(panic = "abort")
            || attempt.stage == AttemptStage::Recover
            || !matches!(self.state.pending, Pending::PayCosts { player } if player == attempt.player)
        {
            return Ok((result, None));
        }
        let a = self
            .state
            .announcing
            .as_ref()
            .ok_or(Error::InvalidState("active payment"))?;
        let payer = a.item.controller;
        let followup = self.auto_tap_followup(payer, options)?;
        // A parent can be suspended during an entry, a replacement or another player's choice.
        // A pay request does not authorize making declarations or committing a contributor selection.
        if !self.simple_payment_window(a)
            || a.total_cost.is_none()
            || self.funding_goal(a).snow_cost() != 0
            || self.state.entry_batch.is_some()
            || self.state.replacements.is_some()
            || self.mana_tap_bonus_pending()
        {
            return Ok((result, None));
        }
        let direct = self.bounded_tap_interactions();
        let inventory = self.auto_tap_inventory_world(payer, direct);
        // Large boards can still yield an exact inventory shortfall. Only
        // use the narrow pricing view for that diagnostic. Never execute
        // in it or validate an action against it.
        let pricing = match inventory.as_deref() {
            _ if direct => self,
            Some(world) => world,
            None => return Ok((result, None)),
        };
        let Some(request) = pricing.announcement_payment_request(actor) else {
            return Ok((result, None));
        };
        if request.additional_generic != 0
            || a.cast_costs.as_ref().is_some_and(|costs| {
                costs.mana_paid
                    || costs.mana_closed && costs.active_clause() != Some(CastCostClause::Mana)
            })
        {
            return Ok((result, None));
        }
        let cost = ManaCost {
            colored: request.required,
            generic: request.generic,
        };
        let purpose = pricing
            .purpose_for_item(&a.item)
            .with_live_characteristics(pricing, a.item.controller)
            .with_required(pricing.funding_goal(a).required);
        let mut pool = pricing.available_mana(a.item.controller, purpose);
        let reserved_life = self
            .auto_tap_obligations(a)
            .map(Announcement::unpaid_auto_tap_life)
            .sum();
        let treasure_preference =
            self.auto_tap_treasure_preference(a, reserved_life, inventory.is_some());
        let avoid_treasure = treasure_preference.is_lt();
        let mut treasure_pool = [0u32; 6];
        let mut followup_pool = pool;
        for lot in self.mana_lots(a.item.controller) {
            if lot.quality.eligible(purpose) {
                for (i, amount) in lot.amounts.into_iter().enumerate() {
                    let amount = u32::try_from(amount).capacity("subset of representable pool");
                    if lot.quality.restriction == ManaRestrictionView::Nongeneric
                        || lot.quality.treasure_source && avoid_treasure
                    {
                        pool[i] -= amount;
                    } else if lot.quality.treasure_source {
                        treasure_pool[i] += amount;
                    }
                    if lot.quality.restriction != ManaRestrictionView::Unrestricted
                        || lot.quality.treasure_source && avoid_treasure
                    {
                        followup_pool[i] -= amount;
                    }
                }
            }
        }
        let mut inputs = inventory.as_ref().map_or_else(TapInputs::default, |world| {
            ability_evaluation::during_visit(world.as_ref(), || {
                world.auto_tap_inputs(a, purpose, options, avoid_treasure, reserved_life)
            })
        });
        let bonus = SpendBonus {
            distinct_colors: if options.prefer_distinct_colors == 0
                && a.item.kind == StackKind::Spell
                && a.item.source.is_some_and(|source| {
                    source.card.entry_counter_rules().iter().any(|rule| {
                        matches!(
                            rule.amount,
                            EntryCounterAmount::ColorsSpent
                                | EntryCounterAmount::ColorsSpentKind(CounterKind::PlusOne)
                        )
                    })
                }) {
                5
            } else {
                options.prefer_distinct_colors
            },
            treasure: treasure_preference.is_gt(),
        };
        let Some(solution) = inputs.solve_with_followup(
            cost,
            Pools {
                eligible: pool,
                treasure: treasure_pool,
                followup: followup_pool,
            },
            followup,
            bonus,
        ) else {
            if inventory.is_some() {
                result.status = AutoTapStatus::InsufficientSupportedMana;
            }
            return Ok((result, None));
        };
        if solution.taps.len() >= limits::MAX_ACTIONS || !direct {
            return Ok((result, None));
        }
        let selected: Vec<_> = solution
            .taps
            .iter()
            .map(|&(source, mode)| inputs.actions[source][mode].clone())
            .collect();
        let Some(proof) = self.prove_tap_trace(&selected) else {
            return Ok((result, None));
        };
        // One branch executes the selected actions. A rejected payment or an unexpected
        // decision drops that branch, including its provisional taps and mana-window state.
        let mut branch = self.clone();
        let mut actions = Vec::with_capacity(solution.taps.len() + 1);
        for (source, mode) in solution.taps {
            let action = inputs.actions[source][mode].clone();
            if inputs.sources[source].modes[mode].pain
                && let Action::ActivateMana { card, ability, .. } = &action
                && branch.state.players[payer.index()].life
                    <= reserved_life
                        + i128::from(branch.mana_activation_life_increase(*card))
                        + i128::from(
                            branch.state.objects[*card as usize]
                                .card
                                .activation(*ability)
                                .cost
                                .life,
                        )
            {
                return Ok((result, None));
            }
            match branch.apply_primitive(actor, action.clone(), Some(&proof), before_action) {
                Ok(()) => actions.push(action),
                Err(Error::IllegalAction | Error::WrongActor | Error::GameOver) => {
                    return Ok((result, None));
                }
                Err(error) => return Err(error),
            }
            if branch.actor() != Some(actor)
                || !matches!(branch.state.pending, Pending::PayCosts { player } if player == payer)
                || branch.state.announcing.as_ref().map(|a| a.attempt_id) != Some(attempt_id)
                || branch.state.entry_batch.is_some()
                || branch.state.replacements.is_some()
                || branch.mana_tap_bonus_pending()
            {
                return Ok((result, None));
            }
        }
        let pay = Action::PayCosts {
            payment: solution.payment,
        };
        if !avoid_treasure
            && solution.prefer_treasure
            && branch
                .auto_tap_treasure_preference(
                    branch
                        .state
                        .announcing
                        .as_ref()
                        .ok_or(Error::InvalidState("active announcement"))?,
                    reserved_life,
                    false,
                )
                .is_lt()
        {
            return Ok((result, None));
        }
        match branch.apply_primitive(actor, pay.clone(), None, before_action) {
            Ok(()) => actions.push(pay.clone()),
            Err(Error::IllegalAction | Error::WrongActor | Error::GameOver) => {
                return Ok((result, None));
            }
            Err(error) => return Err(error),
        }
        let lot_debits = branch.auto_tap_lot_debits(treasure_preference);
        while let Some(range) = branch.mana_lot_spend_range() {
            if actions.len() == limits::MAX_ACTIONS
                || range.action != pay
                || branch.actor() != Some(actor)
            {
                return Ok((result, None));
            }
            let desired = lot_debits[range.lot][range.color].clamp(range.minimum, range.maximum);
            let amount = range.values.as_ref().map_or(desired, |values| {
                let next = values.partition_point(|v| *v < desired);
                values.get(next).copied().unwrap_or(range.maximum)
            });
            let action = Action::ChooseManaLotSpend { amount };
            branch.apply_primitive(actor, action.clone(), None, before_action)?;
            actions.push(action);
        }
        // Mana abilities can complete by resuming their parent without entering the stack.
        let completed = branch
            .last_attempt_outcome_view(actor)
            .is_some_and(|outcome| {
                outcome.attempt_id == attempt_id && outcome.outcome == AttemptOutcome::Completed
            });
        let paid = branch.state.announcing.as_ref().is_some_and(|a| {
            a.attempt_id == attempt_id
                && (a.cast_costs.as_ref().is_some_and(|costs| costs.mana_paid)
                    || branch.activation_mana_spent(a))
        });
        if !completed && !paid {
            return Ok((result, None));
        }
        result.status = if completed {
            AutoTapStatus::Completed
        } else {
            AutoTapStatus::Paid
        };
        result.actions = actions;
        result.payment = Some(solution.payment);
        Ok((result, Some(branch)))
    }
}

impl Announcement {
    /// Life already committed by the enclosing action is unavailable for optional source costs.
    fn unpaid_auto_tap_life(&self) -> i128 {
        let mut life = match (self.item.kind, self.item.source) {
            (StackKind::ActivatedAbility { ability }, Some(source)) => {
                let route = self.activation_cost_route;
                let printed = if route.replaces_printed_cost() {
                    0
                } else {
                    source.card.activation(ability).cost.life
                };
                i128::from(printed)
                    + i128::from(route.extra_life())
                    + i128::from(self.item.mana_activation_life_increase)
            }
            _ => 0,
        };
        let mut additional_paid = self.additional_paid;
        if let Some(costs) = &self.cast_costs {
            for row in &costs.clauses {
                match row.clause {
                    CastCostClause::Life(amount) | CastCostClause::AlternativeLife(amount)
                        if !row.paid =>
                    {
                        life += i128::from(amount);
                    }
                    CastCostClause::Additional => additional_paid = row.paid,
                    _ => {}
                }
            }
        }
        if !additional_paid
            && let Some(spec) = self.additional_cost()
            && (self.additional_life || matches!(spec.kind, EffectChoiceKind::PayLife(_)))
        {
            life += i128::from(spec.kind.additional_life_payment().unwrap_or(0));
        }
        life
    }
}
