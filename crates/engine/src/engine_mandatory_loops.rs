//! Conservative CR104.4b proofs for closed exile/return and damage cycles.
//!
//! This is not a decision-count heuristic. Unsupported programs, optional
//! choices and any unexplained state change leave the game running normally.
use super::*;
use crate::cards::{SpellReductionAmount, StaticAbilityFragment};

fn pure_exiler(card: Card) -> bool {
    let triggers = card.triggers();
    !card.is_creature()
        && triggers.len() == 1
        && triggers[0].condition == TriggerCondition::SelfEnters
        && matches!(
            triggers[0].program,
            [Instruction::ExileUntilSourceLeaves(
                crate::cards::ExileFollowUp::None
            )] | [Instruction::ExileBattlefieldUntilSourceLeaves { .. }]
        )
        && matches!(
            triggers[0].targets,
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object(ObjectTarget {
                    zone: TargetZone::Battlefield,
                    ..
                }),
                min: 1,
                max: 1
            }) | TargetPlan::Single(TargetSpec {
                rule: TargetRule::None,
                min: 0,
                max: 0
            })
        )
        && card.entry_tapped() == crate::cards::EntryTapped::Never
        && card.entry_counter_rules().is_empty()
        && card.devour().is_none()
        && card.entry_choice().is_none()
        && card.chosen_entry_counters().is_none()
        && card.activations().iter().all(|ability| {
            use crate::cards::{ActivationGuard, ActivationOrigin, EffectChoiceKind};
            ability.guard == ActivationGuard::Always
                && ability.origin == ActivationOrigin::Battlefield
                && !ability.cycling
                && !ability.exhaust
                && ability.cost.remove.is_none()
                && ability.cost.loyalty.is_none()
                && ability
                    .cost
                    .additional
                    .is_none_or(|cost| cost.kind == EffectChoiceKind::DiscardLegendary)
                && matches!(
                    ability.program,
                    [Instruction::Draw(
                        PlayerSet::Controller,
                        AmountValue::Fixed(1)
                    )] | [Instruction::PutCounters {
                        subject: Subject::Targets,
                        kind: CounterKind::PlusOne,
                        amount: AmountValue::Fixed(1)
                    }] | [
                        Instruction::LinkedExileToGraveyardTokens { .. },
                        Instruction::SacrificeSource
                    ]
                )
        })
        && card.static_fragments().all(|fragment| {
            matches!(
                fragment,
                StaticAbilityFragment::StartYourEngines
                    | StaticAbilityFragment::SourceMaxSpeedActivation(_)
            )
        })
}

fn map_reference(r: ObjectRef, before: &State, after: &State, ids: &[CardId]) -> Option<ObjectRef> {
    if !ids.contains(&r.card) {
        return Some(r);
    }
    let generation = i128::from(r.generation)
        - i128::from(after.objects[r.card as usize].generation)
        + i128::from(before.objects[r.card as usize].generation);
    Some(ObjectRef {
        card: r.card,
        generation: u64::try_from(generation).ok()?,
    })
}

fn same_announcement(
    a: &Announcement,
    b: &Announcement,
    before: &State,
    after: &State,
    ids: &[CardId],
) -> bool {
    let mut candidate = b.clone();
    let offset =
        i128::from(b.item.id) - i128::from(after.next_stack_id) + i128::from(before.next_stack_id);
    let Ok(id) = u64::try_from(offset) else {
        return false;
    };
    candidate.item.id = id;
    if let Some(source) = &mut candidate.item.source {
        let Some(mapped) = map_reference(source.object, before, after, ids) else {
            return false;
        };
        source.object = mapped;
    }
    if let Some(object) = &mut candidate.item.entering_object {
        let Some(mapped) = map_reference(*object, before, after, ids) else {
            return false;
        };
        *object = mapped;
    }
    if let Some(event) = &mut candidate.item.event_object {
        if event.facts != EventObjectFacts::Identity {
            return false;
        }
        let Some(mapped) = map_reference(event.object, before, after, ids) else {
            return false;
        };
        event.object = mapped;
        if let Some(objects) = &mut event.semantic_objects {
            for reference in objects.iter_mut() {
                let DamageSourceRef::Object(object) = reference else {
                    return false;
                };
                let Some(mapped) = map_reference(*object, before, after, ids) else {
                    return false;
                };
                *object = mapped;
            }
        }
    }
    // Typed equality includes all private/nonserialized packet witnesses.
    *a == candidate
}

fn normalized(mut after: State, before: &State, ids: &[CardId]) -> Option<State> {
    if !same_announcement(
        before.announcing.as_ref()?,
        after.announcing.as_ref()?,
        before,
        &after,
        ids,
    ) {
        return None;
    }
    let map = |r| map_reference(r, before, &after, ids);
    let mut links = after.exile_links.clone();
    for row in &mut links {
        row.source = map(row.source)?;
        row.exiled = map(row.exiled)?;
    }
    let mut entered = after.entered_this_turn.clone();
    if let Some(rows) = &mut entered {
        // The admitted cycle contains only noncreature pure exilers and inert
        // lands, with no observer that can read entry history. Their exact old
        // incarnations are retained for LKI damage generally, but add no choice
        // or observable difference in this closed cycle. Preserve every other
        // object's history and restore only these proven-inert IDs.
        rows.retain(|row| !ids.contains(&row.object.card));
        let unchanged = before
            .entered_this_turn
            .as_ref()
            .map_or_else(Vec::new, |original| {
                original
                    .iter()
                    .filter(|row| !ids.contains(&row.object.card))
                    .cloned()
                    .collect()
            });
        if rows.as_slice() != unchanged.as_slice() {
            return None;
        }
        entered = before.entered_this_turn.clone();
    }
    // Pure entry programs do not read this counter. All other battlefield
    // observers and generated/layered abilities are excluded by admission.
    for p in 0..2 {
        after.players[p].nonland_permanents_entered_this_turn =
            before.players[p].nonland_permanents_entered_this_turn;
        after.players[p].lands_entered_this_turn = before.players[p].lands_entered_this_turn;
    }
    turn_facts::TurnEventHistory::normalize_inert_artifact_entries(
        before.turn_event_history.as_deref(),
        &mut after.turn_event_history,
    );
    if !roles::same_inert_loop_timestamps(before, &after, ids) {
        return None;
    }
    after.roles = before.roles.clone();
    for &id in ids {
        after.objects[id as usize].generation = before.objects[id as usize].generation;
    }
    after.exile_links = links;
    after.entered_this_turn = entered;
    after.announcing = before.announcing.clone();
    after.next_stack_id = before.next_stack_id;
    Some(after)
}

impl Game {
    pub(super) fn prove_mandatory_exile_loop(&self) -> bool {
        if !matches!(self.state.pending, Pending::Targets { .. })
            || self.state.outcome.is_some()
            || self.state.exile_links.is_empty()
        {
            return false;
        }
        let Some(announcement) = &self.state.announcing else {
            return false;
        };
        if !announcement.trigger
            || !matches!(
                announcement.item.program(),
                Some((
                    _,
                    [Instruction::ExileUntilSourceLeaves(
                        crate::cards::ExileFollowUp::None
                    )]
                ))
            )
        {
            return false;
        }
        if auto_tap::limits::active() {
            auto_tap::limits::hand_off();
        }
        // Only printed pure exilers and inert noncreature lands may observe the
        // cycle. No generated abilities, replacement/zone rules or copies.
        if self.state.mana_lots.is_some()
            || self.state.library_top.is_some()
            || self
                .state
                .outside_game
                .as_ref()
                .is_some_and(|outside| outside.plays_remaining != [0; 2])
            || self.state.players.iter().any(|p| {
                p.library_top_life_play || p.library_top_play || p.opposing_library_top_play
            })
            || self.state.zone_rules.is_some()
            || self.state.replacements.is_some()
            || self.state.temporary_abilities.is_some()
            || self.state.self_granted_abilities.is_some()
            || self.state.copy_recipes.is_some()
            || self.state.temporary_copies.is_some()
            || self.state.trigger_multiplicity.is_some()
            || self.state.player_control.is_some()
            || self.state.controls.is_some()
            || self.state.temporary_controls.is_some()
        {
            return false;
        }
        // Counter-dependent cast timing/alternative costs in hidden zones
        // could introduce an escape after a later iteration. Decline them.
        if self.state.objects.iter().any(|o| {
            o.zone != Zone::Library
                && (o.card.cast_timing_guard() != StepGuard::Always
                    || o.card
                        .cost_alternative_guard()
                        .is_some_and(|g| g != StepGuard::Always)
                    || o.card.cost_reductions().any(|reduction| {
                        reduction.guard != StepGuard::Always
                            || matches!(
                                reduction.amount,
                                SpellReductionAmount::Stat { .. }
                                    | SpellReductionAmount::ColoredStat { .. }
                            )
                    })
                    || (o.zone != Zone::Battlefield
                        && o.card
                            .triggers()
                            .iter()
                            .any(|t| t.condition.origin().is_some())))
        }) {
            return false;
        }
        let mut ids = Vec::new();
        for (id, object) in self.state.objects.iter().enumerate() {
            if object.zone == Zone::Battlefield {
                if object.card.is_land()
                    && !object.card.is_creature()
                    && object.card.static_ability_groups().is_empty()
                    && object
                        .card
                        .triggers()
                        .iter()
                        .all(|t| t.condition == TriggerCondition::SelfEnters)
                {
                    continue;
                }
                if !pure_exiler(object.card)
                    || object.is_token()
                    || object.is_spell_copy()
                    || object.attached_to.is_some()
                {
                    return false;
                }
                if ids.len() == 3 {
                    return false;
                }
                ids.push(id as CardId);
            }
        }
        for link in &self.state.exile_links {
            for id in [link.source.card, link.exiled.card] {
                let object = &self.state.objects[id as usize];
                if !pure_exiler(object.card)
                    || !matches!(object.zone, Zone::Battlefield | Zone::Exile)
                    || object.is_token()
                    || object.is_spell_copy()
                {
                    return false;
                }
                if !legality_work::rows(&ids).contains(&id) {
                    if ids.len() == 3 {
                        return false;
                    }
                    ids.push(id);
                }
            }
        }
        if ids.len() != 3 {
            return false;
        }
        let mut probe = self.clone();
        for _ in 0..32 {
            let mut actions = probe
                .legal_actions()
                .into_iter()
                .filter(|a| *a != Action::Concede);
            let Some(action) = actions.next() else {
                return false;
            };
            if actions.next().is_some()
                || !matches!(action, Action::Pass | Action::ChooseTarget { .. })
            {
                return false;
            }
            let Some(actor) = probe.semantic_actor() else {
                return false;
            };
            // Generated legal actions, on a disposable owned clone. The raw
            // transaction avoids recursively entering this proof.
            let applied = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                probe.apply_transaction(actor, action)
            }));
            if !matches!(applied, Ok(Ok(()))) || probe.state.outcome.is_some() {
                return false;
            }
            if matches!(probe.state.pending, Pending::Targets { .. })
                && normalized(probe.state.clone(), &self.state, &ids)
                    .is_some_and(|s| s == self.state)
            {
                return true;
            }
        }
        false
    }
}

// A loop may increase the recorded damage even though every player is
// protected. A guard, cost reduction or other rule reading one of those
// totals could eventually offer an escape. Track those reads throughout
// both the legal menu and resolution, including projected payment worlds.
thread_local! {
    static DAMAGE_TOTAL_READ: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

pub(super) fn reads_damage_total() {
    if DAMAGE_TOTAL_READ.get().is_some() {
        DAMAGE_TOTAL_READ.set(Some(true));
    }
}

impl Game {
    pub(super) fn prove_mandatory_damage_loop(&self) -> bool {
        if self
            .state
            .delayed_target_events
            .as_ref()
            .is_none_or(|rows| rows.len() < 2)
            || self
                .state
                .stack
                .last()
                .is_none_or(|item| item.damage_received.is_none())
            || self.state.pending != Pending::Priority
            || self.state.passes != 0
            || self.state.outcome.is_some()
        {
            return false;
        }
        auto_tap::limits::manual_only();
        let prior = DAMAGE_TOTAL_READ.replace(Some(false));
        let result = transaction::capture(|| self.closed_damage_cycle());
        let read = DAMAGE_TOTAL_READ.replace(prior);
        read == Some(false) && matches!(result, Ok(Some(())))
    }

    /// Require an uninterrupted resolution with no choices for either seat.
    /// Incomplete menus and suspended replacements cannot establish a loop.
    fn resolve_forced_damage_watch(&mut self) -> Option<DamageReceivedView> {
        let item = self.state.stack.last()?;
        let hit = item.damage_received.as_deref()?.clone();
        if !matches!(item.kind, StackKind::TriggeredAbility { .. })
            || item.event_object.as_ref()?.object != hit.recipient
            || item.id.checked_add(1)? != self.state.next_stack_id
            || !matches!(
                item.program(),
                Some((
                    _,
                    [Instruction::EventObjectDamagesOtherCreaturesAndPlayers(
                        AmountValue::DamageReceivedAmount
                    )]
                ))
            )
        {
            return None;
        }
        for _ in 0..2 {
            if self.state.pending != Pending::Priority
                || self.check_work(|| {
                    self.visit_actions(|a| !matches!(a, Action::Concede | Action::Pass))
                })?
            {
                return None;
            }
            self.apply_transaction(self.semantic_actor()?, Action::Pass)
                .ok()?;
        }
        Some(hit)
    }

    fn closed_damage_cycle(&self) -> Option<()> {
        let mut probe = self.clone();
        let a = probe.resolve_forced_damage_watch()?;
        let b = probe.resolve_forced_damage_watch()?;
        if a.recipient == b.recipient || a.amount == 0 || a.amount != b.amount {
            return None;
        }
        let mut expected = self.state.clone();
        for (from, to) in [(a.recipient, b.recipient), (b.recipient, a.recipient)] {
            // Marks are read by lethal and excess calculations. Additional
            // marks leave both answers unchanged only once lethal is reached.
            if !self.on_battlefield(from.card)
                || self.object_ref(from.card) != from
                || !self.is_creature(from.card)
                || self.lethal_damage_to_creature(from.card, false) != 0
                || !self.keywords(from.card).contains(Keywords::INDESTRUCTIBLE)
            {
                return None;
            }
            let damage = &mut expected.objects[to.card as usize].damage;
            *damage = damage.checked_add(i128::try_from(a.amount).ok()?)?;
            // Require both exact source/recipient rows to exist already.
            // All event flags and controller/type histories must be stable.
            let row = expected
                .permanent_damage_history
                .as_mut()?
                .iter_mut()
                .find(|row| row.view.source == from && row.view.recipient == to)?;
            row.view.amount = row.view.amount.checked_add(a.amount)?;
            let source = self.damage_source(from.card);
            damage_triggers::add_noncombat_color_totals(
                &mut expected.players[source.controller.index()]
                    .noncombat_damage_dealt_by_color_this_turn,
                source.facts.colors(),
                a.amount,
            );
        }
        // The same exact trigger must recur, including its full frozen
        // packet. No differences in life, spendable shields, choices, lower
        // stack items, hidden information or any other state are admitted.
        expected.stack.last_mut()?.id = expected.next_stack_id.checked_add(1)?;
        expected.next_stack_id = expected.next_stack_id.checked_add(2)?;
        (probe.state == expected).then_some(())
    }
}
