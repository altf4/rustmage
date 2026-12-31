//! Inserted phases and source-independent repeated combat packets.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct MainPhaseCombatView {
    /// Inserted combats not yet begun; the current combat is already consumed.
    pub remaining: u64,
    /// Successor of the main phase captured when the effect resolved.
    pub resume: Step,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ScheduledCombatPosition {
    /// Number of pending main-relative combats at the boundary that consumes this row.
    AfterMain(u64),
    /// Index of the combat in the insertion stack, from its oldest end.
    Inserted(u64),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ScheduledCombatTriggerView {
    pub position: ScheduledCombatPosition,
    pub trigger: SpellView,
}

/// A run of identical phases at the next combat boundary, newest first in observations.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AfterCombatPhaseView {
    pub first_step: Step,
    pub remaining: u128,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub land_creature_attackers_only: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn begin_combat_rules_turn(&mut self) {
        let Some(mut rules) = self.state.combat_rules.take() else {
            return;
        };
        let active = self.state.active;
        let mut continuing = rules.require_all_attack_until_next_turn;
        continuing[active.index()] = 0;
        let mut opposing = rules.require_opposing_attack_until_next_turn;
        opposing[active.index()] = 0;
        let mut attack_taxes = rules.attack_taxes_until_next_turn;
        attack_taxes[active.index()] = 0;
        let turn = self.state.turn;
        rules.turn_callbacks.retain_mut(|row| {
            if row.expiry != Some(TurnCallbackExpiry::EndOfNextTurn) {
                return false;
            }
            if row.item.controller == active {
                row.expiry = Some(TurnCallbackExpiry::EndOfTurn(turn));
            }
            true
        });
        rules.planeswalker_attack_requirements.retain_mut(|row| {
            if row.first_declaration_reached || !self.attack_requirement_pair_exists(*row) {
                return false;
            }
            let attacker = &self.state.objects[row.attacker.card as usize];
            row.next_controller_turn = (attacker.controller == active).then_some(turn);
            true
        });
        if continuing != [0; 2]
            || opposing != [0; 2]
            || attack_taxes != [0; 2]
            || !rules.turn_callbacks.is_empty()
            || !rules.must_attack_next_combat.is_empty()
            || !rules.planeswalker_attack_requirements.is_empty()
        {
            let turn_callbacks = std::mem::take(&mut rules.turn_callbacks);
            let must_attack_next_combat = std::mem::take(&mut rules.must_attack_next_combat);
            let planeswalker_attack_requirements =
                std::mem::take(&mut rules.planeswalker_attack_requirements);
            *rules = Default::default();
            rules.require_all_attack_until_next_turn = continuing;
            rules.require_opposing_attack_until_next_turn = opposing;
            rules.attack_taxes_until_next_turn = attack_taxes;
            rules.turn_callbacks = turn_callbacks;
            rules.must_attack_next_combat = must_attack_next_combat;
            rules.planeswalker_attack_requirements = planeswalker_attack_requirements;
            self.state.combat_rules = Some(rules);
        }
    }

    pub(super) fn require_targets_attack_next_combat(&mut self, item: &SpellView) {
        let mut recipients: Vec<_> = item
            .targets
            .iter()
            .filter(|&&bound| self.same_target_object(bound))
            .filter_map(|bound| bound.object)
            .filter(|object| self.on_battlefield(object.card))
            .collect();
        if recipients.is_empty() {
            return;
        }
        linear::order(&mut recipients, |r| u128::from(r.card));
        recipients.dedup();
        self.state
            .combat_rules
            .get_or_insert_with(Default::default)
            .must_attack_next_combat
            .extend(recipients);
    }

    pub(super) fn attack_requirement_pair_exists(
        &self,
        row: PlaneswalkerAttackRequirementView,
    ) -> bool {
        [row.attacker, row.defender].into_iter().all(|reference| {
            self.object_ref(reference.card) == reference
                && matches!(
                    self.state.objects[reference.card as usize].zone,
                    Zone::Battlefield | Zone::PhasedOut
                )
        })
    }

    pub(super) fn require_targets_attack_source_next_turn(&mut self, item: &SpellView) {
        let Some(defender) = item.source.map(|source| source.object) else {
            return;
        };
        let requirements: Vec<_> = item
            .targets
            .iter()
            .filter(|&&bound| self.same_target_object(bound))
            .filter_map(|bound| bound.object)
            .map(|attacker| PlaneswalkerAttackRequirementView {
                attacker,
                defender,
                next_controller_turn: None,
                first_declaration_reached: false,
            })
            .filter(|&row| self.attack_requirement_pair_exists(row))
            .collect();
        if !requirements.is_empty() {
            self.state
                .combat_rules
                .get_or_insert_with(Default::default)
                .planeswalker_attack_requirements
                .extend(requirements);
        }
    }

    pub(super) fn latch_planeswalker_attack_requirements(&mut self) {
        let Some(rules) = &mut self.state.combat_rules else {
            return;
        };
        for row in &mut rules.planeswalker_attack_requirements {
            if row.next_controller_turn != Some(self.state.turn) || row.first_declaration_reached {
                continue;
            }
            let attacker = &self.state.objects[row.attacker.card as usize];
            // Control may have changed since untap. Losing and regaining a creature
            // this turn also breaks the continuous control from when the turn began.
            if attacker.controller == self.state.active
                && (!attacker.summoning_sick || attacker.zone == Zone::PhasedOut)
            {
                row.first_declaration_reached = true;
            } else {
                row.next_controller_turn = None;
            }
        }
    }

    pub(super) fn expire_planeswalker_attack_requirements(&mut self) {
        let Some(rules) = &mut self.state.combat_rules else {
            return;
        };
        rules.planeswalker_attack_requirements.retain(|row| {
            if row.next_controller_turn != Some(self.state.turn) {
                return true;
            }
            let attacker = &self.state.objects[row.attacker.card as usize];
            // The next turn expires even if its combat was skipped.
            !row.first_declaration_reached
                && (attacker.controller != self.state.active
                    || attacker.summoning_sick && attacker.zone != Zone::PhasedOut)
        });
    }

    pub(super) fn begin_combat_attack_requirements(&mut self) {
        let Some(rules) = &mut self.state.combat_rules else {
            return;
        };
        let active = self.state.active;
        let objects = &self.state.objects;
        rules.must_attack_next_combat.retain(|&reference| {
            let object = &objects[reference.card as usize];
            if object.generation != reference.generation
                || !matches!(object.zone, Zone::Battlefield | Zone::PhasedOut)
            {
                return false;
            }
            if object.controller == active {
                rules.must_attack_this_combat.push(reference);
                return false;
            }
            true
        });
    }

    pub(super) fn require_all_attacks_until_next_turn(&mut self, controller: Player) {
        let requirements = &mut self
            .state
            .combat_rules
            .get_or_insert_with(Default::default)
            .require_all_attack_until_next_turn[controller.index()];
        *requirements = requirements
            .checked_add(1)
            .capacity("global attack requirements exhausted");
    }

    pub(super) fn global_attack_requirements(&self) -> [usize; 2] {
        self.state
            .combat_rules
            .as_ref()
            .map_or([0; 2], |rules| rules.require_all_attack_until_next_turn)
    }

    pub(super) fn require_opposing_attacks_until_next_turn(&mut self, controller: Player) {
        let requirements = &mut self
            .state
            .combat_rules
            .get_or_insert_with(Default::default)
            .require_opposing_attack_until_next_turn[controller.index()];
        *requirements = requirements
            .checked_add(1)
            .capacity("opposing attack requirements exhausted");
    }

    pub(super) fn require_players_attacks_this_turn(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
    ) {
        for player in self.program_players(players, item) {
            let count = &mut self
                .state
                .combat_rules
                .get_or_insert_with(Default::default)
                .require_attack_until_cleanup[player.index()];
            *count = count
                .checked_add(1)
                .capacity("attack requirements exhausted");
        }
    }

    pub(super) fn opposing_attack_requirements(&self, actor: Player) -> usize {
        self.state.combat_rules.as_deref().map_or(0, |rules| {
            rules.require_opposing_attack_until_next_turn[actor.other().index()]
                .saturating_add(rules.require_attack_until_cleanup[actor.index()])
        })
    }

    pub(super) fn has_global_attack_requirement(&self, actor: Player) -> bool {
        self.global_attack_requirements() != [0; 2] || self.opposing_attack_requirements(actor) != 0
    }

    pub(super) fn prohibit_attacks_on_controller_or_planeswalkers_this_turn(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
    ) {
        for player in self.program_players(players, item) {
            self.state
                .combat_rules
                .get_or_insert_with(Default::default)
                .player_attack_prohibitions[player.index()] |= 1 << item.controller.index();
        }
    }

    pub(super) fn prohibit_attacks_this_turn(&mut self, item: &SpellView, players: PlayerSet) {
        let affected: Vec<_> = self.program_players(players, item).collect();
        for player in affected {
            self.state
                .combat_rules
                .get_or_insert_with(Default::default)
                .cannot_attack_this_turn[player.index()] = true;
        }
    }

    pub(super) fn prohibit_blocks_this_turn(&mut self, item: &SpellView, players: PlayerSet) {
        let affected = self
            .program_players(players, item)
            .fold([false; 2], |mut seats, player| {
                seats[player.index()] = true;
                seats
            });
        if affected != [false; 2] {
            let rules = self.state.combat_rules.get_or_insert_with(Default::default);
            for (prohibited, affected) in rules.cannot_block_this_turn.iter_mut().zip(affected) {
                *prohibited |= affected;
            }
        }
    }

    pub(super) fn prohibit_blocks_by_power_this_turn(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        maximum: AmountValue,
    ) {
        let affected = self
            .program_players(players, item)
            .fold([false; 2], |mut seats, player| {
                seats[player.index()] = true;
                seats
            });
        if affected != [false; 2] {
            let maximum = self.item_amount(maximum, item);
            let rules = self.state.combat_rules.get_or_insert_with(Default::default);
            for (ceiling, affected) in rules
                .blocker_power_ceiling_by_controller_this_turn
                .iter_mut()
                .zip(affected)
            {
                if affected {
                    *ceiling = (*ceiling).max(Some(maximum));
                }
            }
        }
    }

    pub(super) fn require_created_attacks_this_combat(&mut self, created: &[ObjectRef]) {
        if !matches!(
            self.state.step,
            Step::BeginCombat
                | Step::Attackers
                | Step::Blockers
                | Step::FirstStrikeDamage
                | Step::CombatDamage
                | Step::EndCombat
        ) {
            return;
        }
        let actual: Vec<_> = created
            .iter()
            .copied()
            .filter(|r| self.on_battlefield(r.card) && self.object_ref(r.card) == *r)
            .collect();
        if actual.is_empty() {
            return;
        }
        let rows = &mut self
            .state
            .combat_rules
            .get_or_insert_with(Default::default)
            .must_attack_this_combat;
        for object in actual {
            rows.retain(|old| old.card != object.card || *old == object);
            if !rows.contains(&object) {
                rows.push(object);
            }
        }
    }
    pub(super) fn add_combats_after_current_main(&mut self, count: u16) {
        if count == 0 {
            return;
        }
        let resume = match self.state.step {
            Step::Main1 => Step::BeginCombat,
            Step::Main2 => Step::End,
            _ => return,
        };
        let rules = self.state.combat_rules.get_or_insert_with(Default::default);
        if !rules.inserted_phases.is_empty() {
            rules
                .inserted_phases
                .extend(std::iter::repeat_n(Step::BeginCombat, usize::from(count)));
            return;
        }
        let schedule = rules.after_main.get_or_insert(MainPhaseCombatView {
            remaining: 0,
            resume,
        });
        assert_eq!(
            schedule.resume, resume,
            "one current main-phase continuation"
        );
        schedule.remaining = schedule
            .remaining
            .checked_add(u64::from(count))
            .capacity("main-phase combat count exhausted");
    }

    pub(super) fn add_combat_after_current_main_with_trigger(
        &mut self,
        item: &SpellView,
        ability: u16,
    ) {
        if !matches!(self.state.step, Step::Main1 | Step::Main2) {
            return;
        }
        self.add_combats_after_current_main(1);
        let mut trigger = Self::begin_combat_packet(item, ability);
        trigger.id = self.next_stack_id();
        let rules = self.state.combat_rules.as_mut().or_rollback("combat rules");
        let position = if rules.inserted_phases.is_empty() {
            ScheduledCombatPosition::AfterMain(rules.after_main.or_rollback("after main").remaining)
        } else {
            ScheduledCombatPosition::Inserted(
                u64::try_from(rules.inserted_phases.len() - 1)
                    .capacity("inserted phase index exhausted"),
            )
        };
        rules
            .scheduled_combat_triggers
            .get_or_insert_default()
            .push(ScheduledCombatTriggerView { position, trigger });
    }

    fn queue_scheduled_combat_trigger(&mut self, position: ScheduledCombatPosition) {
        let Some(rules) = &mut self.state.combat_rules else {
            return;
        };
        let Some(rows) = &mut rules.scheduled_combat_triggers else {
            return;
        };
        let Some(index) = rows.iter().position(|row| row.position == position) else {
            return;
        };
        let mut packet = rows.remove(index).trigger;
        if rows.is_empty() {
            rules.scheduled_combat_triggers = None;
        }
        packet.id = self.next_stack_id();
        self.state.pending_triggers.push(packet);
    }

    fn take_inserted_phase(&mut self) -> Option<Step> {
        let rules = self.state.combat_rules.as_mut()?;
        let step = rules.inserted_phases.pop()?;
        if step == Step::BeginCombat {
            let index = u64::try_from(rules.inserted_phases.len())
                .capacity("inserted phase index exhausted");
            self.queue_scheduled_combat_trigger(ScheduledCombatPosition::Inserted(index));
        }
        Some(step)
    }

    /// Each pair is inserted after this main, before its older successor (CR500.8).
    pub(super) fn add_combat_main_pairs(&mut self, count: u16) {
        if count == 0 || !matches!(self.state.step, Step::Main1 | Step::Main2) {
            return;
        }
        let natural = if self.state.step == Step::Main1 {
            Step::BeginCombat
        } else {
            Step::End
        };
        let rules = self.state.combat_rules.get_or_insert_with(Default::default);
        if rules.inserted_phases.is_empty() {
            if let Some(old) = rules.after_main.take() {
                rules.inserted_phases.push(old.resume);
                for _ in 0..old.remaining {
                    rules.inserted_phases.push(Step::BeginCombat);
                }
                for row in rules
                    .scheduled_combat_triggers
                    .as_deref_mut()
                    .into_iter()
                    .flatten()
                {
                    if let ScheduledCombatPosition::AfterMain(position) = row.position {
                        row.position = ScheduledCombatPosition::Inserted(position);
                    }
                }
            } else {
                rules.inserted_phases.push(natural);
            }
        }
        for _ in 0..count {
            rules
                .inserted_phases
                .extend([Step::Main2, Step::BeginCombat]);
        }
    }
    pub(super) fn step_after_main(&mut self) -> Step {
        if let Some(step) = self.take_inserted_phase() {
            return step;
        }
        if self.take_main_phase_combat() || self.state.step == Step::Main1 {
            Step::BeginCombat
        } else {
            Step::End
        }
    }
    pub(super) fn take_main_phase_combat(&mut self) -> bool {
        if let Some(schedule) = self
            .state
            .combat_rules
            .as_mut()
            .and_then(|rules| rules.after_main.as_mut())
            && schedule.remaining != 0
        {
            let position = schedule.remaining;
            schedule.remaining -= 1;
            self.queue_scheduled_combat_trigger(ScheduledCombatPosition::AfterMain(position));
            true
        } else {
            false
        }
    }
    pub(super) fn add_combat(&mut self, land_creature_attackers_only: bool) {
        self.insert_after_combat(Step::BeginCombat, 1, land_creature_attackers_only);
    }

    pub(super) fn add_upkeeps_after_combat(&mut self, controller: Player, amount: u128) {
        // CR 500.10a: "you get" cannot add phases to another player's turn.
        if amount != 0 && self.attacking_return_combat(controller) {
            self.insert_after_combat(Step::Upkeep, amount, false);
        }
    }

    fn insert_after_combat(
        &mut self,
        first_step: Step,
        count: u128,
        land_creature_attackers_only: bool,
    ) {
        let rules = self.state.combat_rules.get_or_insert_with(Default::default);
        let phases = &mut rules.after_combat;
        // CR 500.8: the latest added phase occurs first at the same boundary.
        if let Some(last) = phases.last_mut().filter(|last| {
            last.first_step == first_step
                && last.land_creature_attackers_only == land_creature_attackers_only
        }) {
            last.remaining = last
                .remaining
                .checked_add(count)
                .capacity("additional phase count exhausted");
        } else {
            phases
                .try_reserve(1)
                .capacity("additional phase allocation exhausted");
            phases.push(AfterCombatPhaseView {
                first_step,
                remaining: count,
                land_creature_attackers_only,
            });
        }
    }

    fn take_after_combat_phase(&mut self) -> Option<Step> {
        let rules = self.state.combat_rules.as_mut()?;
        rules.land_creature_attackers_only = false;
        let phase = rules.after_combat.last_mut()?;
        let step = phase.first_step;
        rules.land_creature_attackers_only = phase.land_creature_attackers_only;
        phase.remaining -= 1;
        if phase.remaining == 0 {
            rules.after_combat.pop();
        }
        rules.in_inserted_upkeep = step == Step::Upkeep;
        Some(step)
    }

    pub(super) fn step_after_inserted_upkeep(&mut self) -> Option<Step> {
        let rules = self.state.combat_rules.as_mut()?;
        if !std::mem::take(&mut rules.in_inserted_upkeep) {
            return None;
        }
        Some(self.step_after_combat())
    }

    pub(super) fn step_after_combat(&mut self) -> Step {
        if let Some(step) = self.take_after_combat_phase() {
            return step;
        }
        if let Some(step) = self.take_inserted_phase() {
            return step;
        }
        if self.take_main_phase_combat() {
            return Step::BeginCombat;
        }
        self.state
            .combat_rules
            .as_mut()
            .and_then(|rules| rules.after_main.take())
            .map_or(Step::Main2, |schedule| schedule.resume)
    }
    fn begin_combat_packet(item: &SpellView, ability: u16) -> SpellView {
        let mut packet = item.clone();
        packet.kind = StackKind::TriggeredAbility { ability };
        packet.targets.clear();
        packet.clear_initiating_event_references();
        packet.target_type_slots = None;
        packet.mode = None;
        packet.cast = None;
        packet.is_copy = false;
        packet.related_stack = None;
        packet.reflexive_subject = None;
        packet.additional_triggers = 0;
        packet
    }
    pub(super) fn schedule_begin_combat_this_turn(&mut self, item: &SpellView, ability: u16) {
        let mut packet = Self::begin_combat_packet(item, ability);
        packet.id = self.next_stack_id();
        self.state
            .combat_rules
            .get_or_insert_with(Default::default)
            .begin_combat_this_turn
            .get_or_insert_default()
            .push(packet);
    }
    pub(super) fn queue_begin_combat_this_turn(&mut self) {
        let packets: Vec<_> = self
            .state
            .combat_rules
            .as_ref()
            .and_then(|rules| rules.begin_combat_this_turn.as_deref())
            .into_iter()
            .flatten()
            .cloned()
            .collect();
        for mut packet in packets {
            packet.id = self.next_stack_id();
            self.state.pending_triggers.push(packet);
        }
    }
    pub(super) fn live_declared_attackers<'a>(
        &'a self,
        item: &'a SpellView,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        item.reflexive_subject
            .iter()
            .flat_map(|subject| {
                std::iter::once(subject.object).chain(subject.additional_objects.iter().copied())
            })
            .chain(
                item.event_object
                    .iter()
                    .filter(|_| item.reflexive_subject.is_none())
                    .flat_map(|event| {
                        std::iter::once(event.object).chain(
                            event
                                .semantic_objects
                                .as_deref()
                                .into_iter()
                                .flatten()
                                .filter_map(|source| match *source {
                                    DamageSourceRef::Object(object) => Some(object),
                                    DamageSourceRef::StackObject { .. } => None,
                                }),
                        )
                    }),
            )
            .filter(|reference| {
                self.on_battlefield(reference.card) && self.object_ref(reference.card) == *reference
            })
    }

    pub(super) fn creatures_that_attacked_this_turn(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        // Resolve the live set of declarations across all controllers.
        self.state
            .attacked_this_turn
            .iter()
            .copied()
            .filter(|&object| {
                self.on_battlefield(object.card)
                    && self.object_ref(object.card) == object
                    && self.is_creature(object.card)
            })
    }
    pub(super) fn untap_creatures_that_attacked_this_turn(&mut self) {
        let ids: Vec<_> = self
            .creatures_that_attacked_this_turn()
            .map(|object| object.card)
            .collect();
        self.untap_objects(&ids, untap_rules::UntapCause::Effect);
    }
}
