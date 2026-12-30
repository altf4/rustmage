//! A request may validate a fixed number of direct actions. The total is
//! independent of X, the pool and the number of available sources. This is a
//! policy limit, independent of the caller's transactional step limit.
//!
//! Secondary rules queries can be reached through a suspended mana parent,
//! mana lots or SearchGame's exact pre-action observations. They share one
//! allowance. If checking a view would need a speculative search, abandon the
//! entire private branch. Never put an approximate answer in a legal menu.
use super::*;
use std::cell::Cell;

pub(super) const MAX_ACTIONS: usize = 12;
const MAX_QUERIES: usize = 64;
pub(in crate::engine) const MAX_INTERACTIONS: usize = 32;
const MAX_OFF_BATTLEFIELD: usize = 2 * MAX_INTERACTIONS;
pub(super) const MAX_PROVIDERS: usize = 8;
// Projected objects can be looked up in the resource list for each zone
// card. Only plain basic lands can grow independently of that cross-check.
const MAX_OTHER_OBJECTS: usize = 256;

fn active_off_battlefield(zone: Zone) -> bool {
    !matches!(zone, Zone::Battlefield | Zone::Library | Zone::Outside)
}

/// A secondary payment check retains the spell and graveyard cards in
/// its funding state. They count against the same limit as in the live
/// game, separately from permanents. Keep any extra projected library
/// or outside-game witnesses in the smaller allowance.
pub(in crate::engine) fn bounded_auto_resources(
    zones: impl ExactSizeIterator<Item = Zone>,
) -> bool {
    let count = zones.len();
    if count <= MAX_INTERACTIONS {
        return true;
    }
    if count > MAX_INTERACTIONS + MAX_OFF_BATTLEFIELD {
        return false;
    }
    let other = zones.filter(|&zone| active_off_battlefield(zone)).count();
    other <= MAX_OFF_BATTLEFIELD && count - other <= MAX_INTERACTIONS
}

thread_local! {
    static REMAINING: Cell<Option<usize>> = const { Cell::new(None) };
}

// Like a capacity signal, propagate through rule callbacks that only have a
// Boolean return channel. Neither true nor false means "unknown" there.
struct Manual;

pub(in crate::engine) fn hand_off() -> ! {
    std::panic::resume_unwind(Box::new(Manual))
}

pub(in crate::engine) fn active() -> bool {
    REMAINING.get().is_some()
}

/// A caller needing alternatives must leave the private request before
/// constructing a choice tree, even for an action in a recorded menu.
pub(in crate::engine) fn manual_only() {
    if active() {
        hand_off();
    }
}

pub(in crate::engine) fn charge() {
    if let Some(left) = REMAINING.get() {
        REMAINING.set(Some(left.checked_sub(1).unwrap_or_else(|| hand_off())));
    }
}

pub(super) fn bounded<T>(run: impl FnOnce() -> T) -> Option<T> {
    if active() {
        return Some(run());
    }
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            REMAINING.set(None);
        }
    }
    let _reset = Reset;
    REMAINING.set(Some(MAX_QUERIES));
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
        Ok(value) => Some(value),
        Err(reason) if reason.is::<Manual>() => None,
        Err(reason) => std::panic::resume_unwind(reason),
    }
}

/// A declared harmonizer is one named object. Untapping one creature or
/// choosing a declared material group after the mana clause only needs an
/// available cohort. Its identities remain the player's choice.
pub(in crate::engine) fn simple_clause(
    clause: CastCostClause,
    additional: Option<AdditionalCost>,
    spell: Option<Card>,
) -> bool {
    match clause {
        CastCostClause::Mana | CastCostClause::Harmonize(_) => true,
        CastCostClause::OriginSacrificeCreature(Some(_)) => {
            spell.and_then(emerge::printed_cost).is_some()
        }
        CastCostClause::Additional => additional.is_some_and(|cost| {
            matches!(cost.kind, EffectChoiceKind::UntapCreatures(amount) if amount.get() == 1)
                || spell.is_some_and(|card| match cost.kind {
                    EffectChoiceKind::SacrificePermanents(_) => {
                        card.additional_cost().is_some_and(|printed| {
                            printed.kind == EffectChoiceKind::SacrificeXPermanents
                        })
                    }
                    EffectChoiceKind::DiscardXCards(Some(_)) => {
                        card.additional_cost().is_some_and(|printed| {
                            printed.kind == EffectChoiceKind::DiscardXCards(None)
                        })
                    }
                    EffectChoiceKind::DiscardCards(_) | EffectChoiceKind::TapPermanents(_) => {
                        card.modal_material_cost().is_some()
                    }
                    _ => false,
                })
        }),
        _ => false,
    }
}

impl Game {
    /// Admission depends on public structure and the payer's own commitments.
    /// Never inspect the identities of library cards or an opponent's hand.
    pub(super) fn simple_payment_window(&self, a: &Announcement) -> bool {
        self.state
            .mana_announcement_stack
            .as_ref()
            .is_none_or(|s| s.len() <= 1)
            && self.mana_lots(a.item.controller).len() <= MAX_ACTIONS
            && !self.foreign_cast_choice_pending()
            && self.bounded_registries()
            // Only a standalone mana-only spell may scale beyond the
            // interaction limit. A child can reactivate a parent's costs,
            // even when the child is a filter in the graveyard and the
            // entire battlefield consists of ordinary basic lands.
            && (self.small_battlefield()
                || a.item.kind == StackKind::Spell
                    && self.state.mana_announcement_stack.as_ref().is_none_or(|s| s.is_empty())
                    && a.cast_costs.is_none()
                    && a.additional_cost().is_none())
            && self.auto_tap_obligations(a).all(|frame| {
                let mut declared = 0;
                frame.visit_declared_cost_objects(|_| declared += 1usize);
                declared <= MAX_ACTIONS
                    && frame.item.targets.len() <= MAX_INTERACTIONS
                    && frame.item.reflexive_subject.as_ref().is_none_or(|subject| {
                        subject.additional_objects.len() <= MAX_INTERACTIONS
                    })
                    // Payment can still place a counter or resolve a mana
                    // effect when the entire amount is already floating.
                    && frame.mana_output.as_ref().is_none_or(|output| {
                        super::deterministic_output(output.recipe)
                    })
                    && frame.item.mana_activation_key().is_none_or(|key| {
                        key.definition.activation_put_counter(key.ability).is_none()
                            && (frame.production.is_none()
                                || key.definition.activation(key.ability).mana_followup().is_none())
                    })
                    && frame.evidence.is_none()
                    && frame.convoke.is_none()
                    // Potential contributors matter before BeginConvoke
                    // and even with a fully funded final payment.
                    && (frame.item.kind != StackKind::Spell
                        || !convoke::item_cost_potential(self, &frame.item)
                            && !delve::item_potential(self, &frame.item))
                    && frame.tap_payment().is_none()
                    && frame.cast_costs.as_ref().is_none_or(|costs| {
                        // An already identified harmonizer costs a single tap.
                        // Leave material subsets, payment orders and alternative
                        // contributors to the caller.
                        costs.clauses.len() <= 2
                            && costs.clauses.iter().all(|row| {
                                row.paid
                                    || simple_clause(
                                        row.clause,
                                        frame.additional_cost(),
                                        frame.item.source
                                            .filter(|_| frame.item.kind == StackKind::Spell)
                                            .map(|source| source.card),
                                    )
                            })
                    })
            })
    }

    // These sparse tables are consulted while pricing *each* source.
    // Gate them before inventory, including a request that cannot be paid.
    fn bounded_registries(&self) -> bool {
        let s = &self.state;
        if s.objects.len() > MAX_OTHER_OBJECTS
            && (!self.plain_basic_board()
                || s.objects
                    .iter()
                    .filter(|o| o.zone != Zone::Battlefield)
                    .nth(MAX_OTHER_OBJECTS)
                    .is_some())
        {
            return false;
        }
        s.attachment_sources.len() <= MAX_PROVIDERS
            && s.exile_links.len() <= MAX_PROVIDERS
            && s.attack_enlist.is_none()
            && s.saddle_payment.is_none()
            && s.crew.as_ref().is_none_or(|crew| crew.payment.is_none())
            && s.linked_choices.as_ref().is_none_or(|rows| {
                rows.null_cast_links.len() <= MAX_PROVIDERS && rows.links.len() <= MAX_PROVIDERS
            })
            && s.temporary_copies
                .as_ref()
                .is_none_or(|rows| rows.len() <= MAX_PROVIDERS)
            && s.copy_grant_origins
                .as_ref()
                .is_none_or(|rows| rows.len() <= MAX_PROVIDERS)
            && s.granted_exhaust_uses
                .as_ref()
                .is_none_or(|rows| rows.len() <= MAX_INTERACTIONS)
            && s.borrowed_uses
                .as_ref()
                .is_none_or(|rows| rows.len() <= MAX_INTERACTIONS)
            && s.copy_recipes
                .as_ref()
                .is_none_or(|rows| rows.len() <= MAX_PROVIDERS)
            && s.power_up_uses
                .as_ref()
                .is_none_or(|rows| rows.len() <= MAX_PROVIDERS)
            && s.roles.as_ref().is_none_or(|r| {
                r.merged.is_none()
                    && r.melded_permanents.is_empty()
                    && r.returned_auras.is_none()
                    && [
                        r.characteristic_sources.len(),
                        r.animations.len(),
                        r.basic_land_types.len(),
                        r.creature_types.len(),
                        r.keyword_effects.len(),
                        r.harnessed.len(),
                        r.base_stats.len(),
                        r.until_next_turn_stats.len(),
                        r.live_static.len(),
                        r.stat_subjects.len(),
                        r.attached.len(),
                        r.source_linked_effects.len(),
                        r.resolved_ability_modifications.len(),
                        r.ability_removal_sources.len(),
                        r.creature_counter_increases.len(),
                        r.permanent_counter_increases.len(),
                        r.damage_doublers.len(),
                        r.controlled_damage_doublers.len(),
                        r.noncombat_damage_increases.len(),
                        r.player_or_battle_damage_increases.len(),
                    ]
                    .into_iter()
                    .all(|n| n <= MAX_PROVIDERS)
            })
            && s.borrowed_links.is_none()
            && s.borrowed_slots.is_none()
            && s.graveyard_borrowing.is_none()
            && s.temporary_abilities
                .as_ref()
                .is_none_or(|rows| rows.len() <= MAX_PROVIDERS)
            && s.temporary_controls
                .as_ref()
                .is_none_or(|rows| rows.len() <= MAX_PROVIDERS)
            && s.controls.is_none()
            && s.activation_observers
                .as_ref()
                .is_none_or(|rows| rows.len() <= MAX_PROVIDERS)
            && s.manifest.as_ref().is_none_or(|m| m.permanents.is_empty())
            && s.named_counters
                .as_ref()
                .is_none_or(|rows| rows.len() <= MAX_INTERACTIONS)
            && s.self_granted_abilities
                .as_ref()
                .is_none_or(|rows| rows.len() <= MAX_PROVIDERS)
            && s.entry_values
                .as_ref()
                .is_none_or(|rows| rows.len() <= MAX_PROVIDERS)
            && s.attackers.len() <= MAX_INTERACTIONS
            && s.blocking.len() <= MAX_INTERACTIONS
            && s.pending_triggers.len() <= MAX_INTERACTIONS
            && s.ordering_triggers.len() <= MAX_INTERACTIONS
            // A delayed callback may need a complete copy of the spell.
            && s.stack_copy_data.as_ref().is_none_or(|copies| {
                copies.delayed_count() <= MAX_PROVIDERS
            })
            && s.stack.len() <= MAX_INTERACTIONS
    }

    /// A recorded payment needs both players' observations before each
    /// primitive. Use the same separate zone limits as direct payment, but
    /// keep the battlefield bound even when all the lands are basic.
    pub(in crate::engine) fn bounded_payment_view(&self) -> bool {
        [Player::P0, Player::P1]
            .into_iter()
            .all(|p| self.mana_lots(p).len() <= MAX_INTERACTIONS)
            && self.small_battlefield()
            && self.bounded_tap_context()
    }

    pub(crate) fn auto_payment_observation(
        &self,
        actor: Player,
    ) -> Result<Option<Observation>, Error> {
        // A fresh priority can include unrelated cast, target and activation
        // searches. Only attach a view on the simple occupied-stack path,
        // where the actor has no instant-speed proposal to price.
        let s = &self.state;
        if !self.bounded_payment_view()
            || self.decision_kind() != Some(DecisionKind::Priority)
            || s.stack.is_empty()
            || s.library_top.is_some()
            || s.roles.is_some()
            || s.player_control.is_some()
            || s.outside_game.is_some()
            || s.objects.iter().any(|o| match o.zone {
                Zone::Library | Zone::Stack | Zone::Outside => false,
                Zone::Battlefield => !o.card.is_basic_land(),
                Zone::Hand if o.owner != actor => false,
                Zone::Hand => {
                    o.card.is_instant()
                        || o.card.keywords().contains(Keywords::FLASH)
                        || !o.card.activations().is_empty()
                }
                _ => true,
            })
        {
            return Ok(None);
        }
        bounded(|| self.try_observe(actor)).transpose()
    }

    /// The raw action interpreter can revisit every object for each interacting
    /// source. Limit that independent dimension before even the first tap.
    pub(super) fn bounded_tap_interactions(&self) -> bool {
        // Only the unrecorded path can skip a full menu on a large board
        // of plain basic lands.
        self.bounded_tap_context() && (self.small_battlefield() || self.plain_basic_board())
    }

    fn bounded_tap_context(&self) -> bool {
        let s = &self.state;
        self.bounded_registries()
            && s.static_sources.len() <= MAX_PROVIDERS
            && s.tap_sources.len() <= MAX_PROVIDERS
            && s.roles.as_ref().is_none_or(|r| r.ability_timestamps.len() <= MAX_INTERACTIONS)
            // Count active objects outside the battlefield separately.
            // Their identities, including cards in hidden zones, are irrelevant.
            && s.objects.iter().filter(|o| active_off_battlefield(o.zone))
                .nth(MAX_OFF_BATTLEFIELD).is_none()
    }

    fn small_battlefield(&self) -> bool {
        self.state
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield)
            .nth(MAX_INTERACTIONS)
            .is_none()
    }

    pub(in crate::engine) fn plain_basic_board(&self) -> bool {
        let s = &self.state;
        s.static_sources.is_empty()
            && s.attachment_sources.is_empty()
            && s.tap_sources.is_empty()
            && s.roles.is_none()
            && s.named_counters.is_none()
            && s.copy_recipes.is_none()
            && s.temporary_copies.is_none()
            && s.manifest.is_none()
            && s.objects
                .iter()
                .all(|o| o.zone != Zone::Battlefield || o.card.is_basic_land() && !o.is_token())
    }
}
