//! Frozen state-based events and snapshot-owned legend choices (CR704/101.4).
use super::*;

#[cfg(feature = "test-support")]
thread_local! {
    static FULL_CHECKS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(feature = "test-support")]
impl Game {
    /// Differential tests can replay an independent branch through every
    /// full SBA check. This switch never enters a game or a saved position.
    pub fn with_full_sba_checks<T>(run: impl FnOnce() -> T) -> T {
        struct Reset(bool);
        impl Drop for Reset {
            fn drop(&mut self) {
                FULL_CHECKS.set(self.0);
            }
        }
        let _reset = Reset(FULL_CHECKS.replace(true));
        run()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LegendGroup {
    pub controller: Player,
    pub name: &'static str,
    pub objects: legality_work::Rows<ObjectRef>,
    pub keep: Option<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SbaBatch {
    resume: Pending,
    deaths: legality_work::Rows<CardId>,
    destruction_deaths: legality_work::Rows<CardId>,
    ceased: legality_work::Rows<CardId>,
    detached: legality_work::Rows<ObjectRef>,
    pairs: legality_work::Rows<(ObjectRef, u64)>,
    lost: [bool; 2],
    completed_dungeons: [bool; 2],
    pub groups: legality_work::Rows<LegendGroup>,
    pub roles: legality_work::Rows<RoleGroupView>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SbaBatch {
    fn changes_state(&self) -> bool {
        !self.deaths.is_empty()
            || !self.destruction_deaths.is_empty()
            || !self.detached.is_empty()
            || !self.ceased.is_empty()
            || !self.pairs.is_empty()
            || !self.groups.is_empty()
            || !self.roles.is_empty()
            || self.lost.iter().any(|&lost| lost)
            || self.completed_dungeons != [false; 2]
    }

    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.resume.owned_bytes()
            + (self.deaths.len() + self.destruction_deaths.len() + self.ceased.len())
                * std::mem::size_of::<CardId>()
            + self.pairs.len() * std::mem::size_of::<(ObjectRef, u64)>()
            + self.detached.len() * std::mem::size_of::<ObjectRef>()
            + self.roles.len() * std::mem::size_of::<RoleGroupView>()
            + self.roles.iter().map(|g| g.objects.len()).sum::<usize>()
                * std::mem::size_of::<ObjectRef>()
            + self.groups.len() * std::mem::size_of::<LegendGroup>()
            + self.groups.iter().map(|g| g.objects.len()).sum::<usize>()
                * std::mem::size_of::<ObjectRef>()
    }
}

/// Filter only the creature death checks in one immutable SBA batch. Keep
/// the proof local to the current world, including on a second pass after
/// simultaneous deaths. Changing a provider can affect every recipient.
struct LocalCreatureStats {
    positive: [Option<Card>; 8],
}

impl LocalCreatureStats {
    fn for_batch(state: &State) -> Option<Self> {
        #[cfg(feature = "test-support")]
        if FULL_CHECKS.get() {
            return None;
        }
        // Layer 7 setters, animations, switches and live effects use roles.
        // Other bonuses can come from copies, attachments, chosen values,
        // self grants, named counters, or printed static providers. Pure
        // replacements can change a future event but never the current stats.
        (state.roles.is_none()
            && state.copy_recipes.is_none()
            && state.crew.is_none()
            && state.attachment_sources.is_empty()
            && state.self_granted_abilities.is_none()
            && state.named_counters.is_none()
            && state.entry_values.is_none()
            && state.linked_choices.is_none()
            && state.static_sources.iter().all(|&id| {
                state.objects[id as usize]
                    .card
                    .static_fragments()
                    .all(|fragment| {
                        matches!(
                            fragment,
                            crate::cards::StaticAbilityFragment::Replacement(..)
                        )
                    })
            }))
        .then_some(Self {
            positive: [None; 8],
        })
    }

    fn survives(&mut self, object: &Object) -> bool {
        // Even two identical tokens can have different damage and counters.
        // Leave growth to the checked arithmetic in layered_stats. The only
        // remaining modifier, a u64 +1/+1 count, cannot overflow an i32
        // printed value widened to i128 or reduce positive toughness.
        if object.deathtouch_since_sba
            || object.damage != 0
            || object.counters.minus_one != 0
            || object.growth != Stats::default()
        {
            return false;
        }
        let card = object.card;
        let slot = card.index() % self.positive.len();
        if self.positive[slot] != Some(card) {
            if !matches!(card.effect(), Effect::Creature(_, toughness) if toughness > 0)
                || card.vehicle_stats().is_some()
                || card.dynamic_stats().is_some()
            {
                return false;
            }
            self.positive[slot] = Some(card);
        }
        true
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Track attacked permanent types at each continuous-effect boundary.
    fn refresh_combat_defender_types(&mut self) {
        let mut current = Vec::<(ObjectRef, u16)>::new();
        for attack in &self.state.attackers {
            let Some(CombatDefender::Battle(object) | CombatDefender::Planeswalker(object)) =
                attack.defender
            else {
                continue;
            };
            if current.iter().any(|(prior, _)| *prior == object) {
                continue;
            }
            let kinds =
                if self.on_battlefield(object.card) && self.object_ref(object.card) == object {
                    self.current_kinds(object.card) & (64 | crate::cards::BATTLE_KIND)
                } else {
                    0
                };
            current.push((object, kinds));
        }
        let removed: Vec<_> = current
            .iter()
            .filter_map(|&(object, kinds)| {
                let old = self
                    .state
                    .combat_defender_types
                    .as_ref()?
                    .iter()
                    .find(|(prior, _)| *prior == object)?
                    .1;
                let walker = old & 64 != 0;
                let battle = old & crate::cards::BATTLE_KIND != 0;
                let now_walker = kinds & 64 != 0;
                let now_battle = kinds & crate::cards::BATTLE_KIND != 0;
                let remove = if walker && battle {
                    (!now_walker && !now_battle)
                        || (now_walker
                            && !now_battle
                            && self.battle_protector(object)
                                != Some(self.state.objects[object.card as usize].controller))
                } else {
                    (walker && !now_walker) || (battle && !now_battle)
                };
                remove.then_some(object)
            })
            .collect();
        for attack in &mut self.state.attackers {
            if matches!(attack.defender, Some(CombatDefender::Battle(r) | CombatDefender::Planeswalker(r)) if removed.contains(&r))
            {
                attack.defender = None;
            }
        }
        current.retain(|(object, _)| !removed.contains(object));
        self.state.combat_defender_types = (!current.is_empty()).then(|| current.into());
    }
    pub(super) fn refresh_combat_battle_types(&mut self) {
        self.refresh_combat_defender_types();
        if self.state.attackers.is_empty() && self.state.blocking.is_empty() {
            self.state.battle_combat_types = None;
            return;
        }
        if self.state.battle_combat_types.as_ref().is_some_and(|old| {
            old.len() == self.state.attackers.len() + self.state.blocking.len()
                && old
                    .iter()
                    .zip(
                        self.state
                            .attackers
                            .iter()
                            .map(|a| a.card)
                            .chain(self.state.blocking.iter().copied()),
                    )
                    .all(|(&(prior, value), id)| {
                        prior == self.object_ref(id)
                            && value == (self.current_kinds(id) & crate::cards::BATTLE_KIND != 0)
                    })
        }) {
            return;
        }
        // A combat creature that becomes a Battle leaves combat, even if
        // it remains a creature. Track each exact combat incarnation.
        let combat_types: Vec<_> = self
            .state
            .attackers
            .iter()
            .map(|a| a.card)
            .chain(self.state.blocking.iter().copied())
            .map(|id| {
                (
                    self.object_ref(id),
                    self.current_kinds(id) & crate::cards::BATTLE_KIND != 0,
                )
            })
            .collect();
        let newly_battles: Vec<_> = combat_types
            .iter()
            .filter_map(|&(object, battle)| {
                (battle
                    && self.state.battle_combat_types.as_ref().is_some_and(|old| {
                        old.iter()
                            .any(|&(prior, was_battle)| prior == object && !was_battle)
                    }))
                .then_some(object)
            })
            .collect();
        for object in newly_battles {
            self.remove_from_combat(object.card, object);
        }
        let retained: Vec<_> = combat_types
            .into_iter()
            .filter(|(object, _)| {
                self.state.attackers.iter().any(|a| a.card == object.card)
                    || self.state.blocking.contains(&object.card)
            })
            .collect();
        self.state.battle_combat_types = (!retained.is_empty()).then(|| retained.into());
    }
    fn collect_sba_batch(&self) -> SbaBatch {
        ability_evaluation::during_visit(self, || self.collect_sba_batch_in_visit())
    }

    fn collect_sba_batch_in_visit(&self) -> SbaBatch {
        let mut batch = SbaBatch {
            resume: self.state.pending.clone(),
            deaths: Default::default(),
            destruction_deaths: Default::default(),
            ceased: Default::default(),
            detached: Default::default(),
            pairs: Default::default(),
            groups: Default::default(),
            roles: Default::default(),
            lost: self.state_based_game_losses(),
            completed_dungeons: self.dungeons_ready_to_complete(),
        };
        // A batch observes one immutable battlefield. Reuse its layer evaluation
        // across creatures, but rebuild it after any batch changes the world.
        let mut local = LocalCreatureStats::for_batch(&self.state);
        let characteristics = std::cell::OnceCell::new();
        let mut legends: [std::collections::BTreeMap<&'static str, Vec<ObjectRef>>; 2] =
            std::array::from_fn(|_| std::collections::BTreeMap::new());
        let objects = &*self.state.objects;
        #[cfg(feature = "test-support")]
        if FULL_CHECKS.get() {
            // Check the block masks against the full rows on the reference
            // branch, without reserving a second table scan.
            assert!(objects.sba_candidates().map(|(i, _)| i).eq(
                objects.iter().enumerate().filter_map(|(i, object)| {
                    (object.zone == Zone::Battlefield
                        || object.is_token()
                        || object.is_spell_copy())
                    .then_some(i)
                })
            ));
        }
        for (index, object) in objects.sba_candidates() {
            let id = index as CardId;
            if object.is_token()
                && !matches!(
                    object.zone,
                    Zone::Battlefield | Zone::PhasedOut | Zone::Outside
                )
            {
                batch.ceased.push(id);
            }
            if object.copy_kind == CopyKind::Spell
                && !matches!(object.zone, Zone::Stack | Zone::Outside)
            {
                batch.ceased.push(id);
                continue;
            }
            if object.copy_kind == CopyKind::Card
                && !matches!(object.zone, Zone::Stack | Zone::Outside)
                && !(object.zone == Zone::Exile && self.keeps_card_copy(self.object_ref(id)))
            {
                batch.ceased.push(id);
                continue;
            }
            if object.zone != Zone::Battlefield {
                continue;
            }
            let kinds = self.object_kinds(id, object);
            let creature = kinds & crate::cards::CREATURE_KIND != 0;
            let battle = kinds & crate::cards::BATTLE_KIND != 0;
            if battle && self.battle_zero_defense_sba(id) {
                batch.deaths.push(id);
            }
            if self.saga_sacrifice_required(id) {
                batch.deaths.push(id);
            }
            if kinds & crate::cards::PLANESWALKER_KIND != 0 && object.counters.loyalty == 0
                && !self.state.objects.iter().enumerate().any(|(provider, source)| {
                    let provider = provider as CardId;
                    source.controller == object.controller
                        && self.active_rule_fragment(provider, |fragment| {
                            matches!(fragment, crate::cards::StaticAbilityFragment::ControlledPlaneswalkersSurviveZeroLoyalty)
                        })
                }) {
                batch.deaths.push(id);
            }
            if battle && object.is_attached() {
                batch.detached.push(self.object_ref(id));
            } else if kinds & crate::cards::ENCHANTMENT_KIND != 0 && self.has_subtype(id, "Aura") {
                // CR303.4d/704.5p: a creature Aura first becomes unattached;
                // the next SBA sees the unattached Aura and puts it away.
                if creature && object.is_attached() {
                    batch.detached.push(self.object_ref(id));
                } else if !returned_auras::enchant_ability_available(self, id)
                    || !match (object.attached_to, object.attached_to_player) {
                        (Some(target), None) => self.battlefield_aura_can_enchant(id, target),
                        (None, Some(player)) => ability_world::player_aura_can_enchant(
                            self,
                            object.card,
                            self.object_name(id),
                            object.controller,
                            player,
                        ),
                        _ => false,
                    }
                {
                    if returned_auras::row(self, id)
                        .is_some_and(|row| row.spec == returned_auras::Spec::Bestow)
                    {
                        batch.detached.push(self.object_ref(id));
                    } else {
                        batch.deaths.push(id);
                    }
                }
            } else if object.attached_to_player.is_some() {
                batch.detached.push(self.object_ref(id));
            } else if let Some(target) = object.attached_to
                && (creature || !equipment::can_attach(self, self.object_ref(id), target))
            {
                batch.detached.push(self.object_ref(id));
            }
            if !self.state.players[object.controller.index()].legend_rule_ignored_this_turn
                && ability_world::CharacteristicWorld::legendary(self, id)
                && !self.state.static_sources.iter().any(|&source| {
                    self.state.objects[source as usize].controller == object.controller
                        && self.active_rule_fragment(source, |fragment| {
                            match fragment {
                                crate::cards::StaticAbilityFragment::ControlledPermanentsIgnoreLegendRule => true,
                                crate::cards::StaticAbilityFragment::ControlledSubtypeIgnoresLegendRule(subtype) => self.has_subtype(id, subtype),
                                _ => false,
                            }
                        })
                })
            {
                let reference = self.object_ref(id);
                for name in characteristic_layers::battlefield_names(self, id)
                    .into_iter()
                    .filter(|name| !name.is_empty())
                {
                    let group = legends[object.controller.index()]
                        .entry(crate::card_names::comparison_key(name))
                        .or_default();
                    if group.last() != Some(&reference) {
                        group.push(reference);
                    }
                }
            }
            if creature && !local.as_mut().is_some_and(|stats| stats.survives(object)) {
                let query = characteristics
                    .get_or_init(|| self.characteristic_query().with_stat_provider_index());
                let stats = query.stats(id);
                if stats.toughness <= 0 {
                    batch.deaths.push(id);
                } else if (object.deathtouch_since_sba
                    || object.damage > 0 && object.damage >= self.lethal_damage_limit(id, stats))
                    && !query.keywords(id).contains(Keywords::INDESTRUCTIBLE)
                {
                    batch.destruction_deaths.push(id);
                }
            }
            let pairs = object.counters.plus_one.min(object.counters.minus_one);
            if pairs > 0 {
                batch.pairs.push((self.object_ref(id), pairs));
            }
        }
        for controller in [self.state.active, self.state.active.other()] {
            let groups = std::mem::take(&mut legends[controller.index()]);
            let first = batch.groups.len();
            for (name, objects) in groups {
                if objects.len() > 1
                    && !batch.groups[first..]
                        .iter()
                        .any(|group| group.objects.as_slice() == objects.as_slice())
                {
                    batch.groups.push(LegendGroup {
                        controller,
                        name,
                        objects: objects.into(),
                        keep: None,
                    });
                }
            }
        }
        batch.roles = self.collect_role_choices(&mut batch.deaths).into();
        batch
    }

    fn needs_start_engines(&self, player: Player) -> bool {
        self.state.players[player.index()].speed == 0
            && self.state.static_sources.iter().copied().any(|id| {
                let object = &self.state.objects[id as usize];
                object.zone == Zone::Battlefield
                    && object.controller == player
                    && object.card.static_fragments().any(|fragment| {
                        matches!(
                            fragment,
                            crate::cards::StaticAbilityFragment::StartYourEngines
                        )
                    })
                    && self.continuous_fragment_available(id, |fragment| {
                        matches!(
                            fragment,
                            crate::cards::StaticAbilityFragment::StartYourEngines
                        )
                    })
            })
    }

    fn battle_protector_update(&self, id: CardId, object: &Object) -> Option<(ObjectRef, Player)> {
        if object.zone != Zone::Battlefield
            || self.current_kinds(id) & crate::cards::BATTLE_KIND == 0
        {
            return None;
        }
        let reference = self.object_ref(id);
        let expected = if self.has_subtype(id, "Siege") {
            object.controller.other()
        } else {
            object.controller
        };
        let prior = self.battle_protector(reference);
        let attacking = self.state.attackers.iter().any(|a| {
            matches!(a.defender, Some(CombatDefender::Battle(r) | CombatDefender::Planeswalker(r)) if r == reference)
        });
        // Replace an ineligible protector even during combat. Choose a missing
        // protector only while no creature is attacking the Battle.
        ((prior.is_some() && prior != Some(expected)) || (prior.is_none() && !attacking))
            .then_some((reference, expected))
    }

    pub(super) fn sba_required(&self) -> bool {
        ability_evaluation::during_visit(self, || {
            [Player::P0, Player::P1]
                .into_iter()
                .any(|player| self.needs_start_engines(player))
                || self.state.objects.battlefield().any(|(id, object)| {
                    self.battle_protector_update(id as CardId, object).is_some()
                })
                || self.collect_sba_batch().changes_state()
        })
    }
    /// Passing priority once changes no inputs to CR 704. Compare at the
    /// actual boundary, after the normal action hooks. Matching just revision
    /// or object storage misses changes to e.g. life, stack, or trigger order.
    pub(super) fn check_priority_boundary(&mut self, handoff: Option<&State>) {
        self.settled_handoff = None;
        #[cfg(feature = "test-support")]
        if FULL_CHECKS.get() {
            return self.state_based_actions();
        }
        if handoff.is_some_and(|s| s.objects.ptr_eq(&self.state.objects) && s == &self.state) {
            return;
        }
        // Save the input, not the result. Reuse requires that the whole scan,
        // trigger placement and subsequent hooks left that input unchanged.
        // A second pass resolves the stack or advances a step and never hits.
        if self.state.pending == Pending::Priority
            && self.state.passes == 0
            && !matches!(self.state.step, Step::Pregame | Step::Untap)
            && self.state.sba_batch.is_none()
            && self.state.entry_batch.is_none()
            && self.state.transform_choices.is_none()
            && self.state.pending_triggers.is_empty()
            && self.state.ordering_triggers.is_empty()
            && !self.state.ending_turn
            && !legality_work::metered()
            && !auto_tap::limits::active()
        {
            let mut expected = self.state.clone();
            expected.priority = expected.priority.other();
            expected.passes = 1;
            self.settled_handoff = Some(std::sync::Arc::new(expected));
        }
        self.state_based_actions();
    }

    pub(super) fn state_based_actions(&mut self) {
        if matches!(self.state.step, Step::Pregame | Step::Untap)
            || self.state.sba_batch.is_some()
            || self.state.outcome.is_some()
            || self.state.entry_batch.is_some()
        {
            return;
        }
        loop {
            auto_tap::limits::charge();
            self.sync_bound_faces();
            if self.state.transform_choices.is_some() {
                return;
            }
            self.refresh_controllers();
            for player in [Player::P0, Player::P1] {
                if self.needs_start_engines(player) {
                    self.state.players[player.index()].speed = 1;
                }
            }
            let protectors: Vec<_> = ability_evaluation::during_visit(self, || {
                self.state
                    .objects
                    .battlefield()
                    .filter_map(|(id, object)| self.battle_protector_update(id as CardId, object))
                    .collect()
            });
            for (reference, player) in protectors {
                self.set_battle_protector(reference, player);
            }
            self.refresh_combat_battle_types();
            // CR506.4: a permanent that stops being a creature leaves combat.
            let no_longer_creatures: Vec<_> = self
                .state
                .attackers
                .iter()
                .map(|a| a.card)
                .chain(self.state.blocking.iter().copied())
                .filter(|&id| !self.is_creature(id))
                .collect();
            for id in no_longer_creatures {
                self.remove_from_combat(id, self.object_ref(id));
            }
            // CR506.4c/d: losing planeswalker type ends only its defending role.
            // Regaining that type later cannot reconnect the existing attack.
            let invalid_defenders: Vec<_> = self
                .state
                .attackers
                .iter()
                .chain(&self.state.selected_attackers)
                .filter_map(|a| match a.defender {
                    Some(CombatDefender::Planeswalker(r))
                        if !self.on_battlefield(r.card)
                            || self.object_ref(r.card) != r
                            || self.current_kinds(r.card) & (64 | crate::cards::BATTLE_KIND)
                                == 0 =>
                    {
                        Some(r)
                    }
                    Some(CombatDefender::Battle(r))
                        if !self.on_battlefield(r.card)
                            || self.object_ref(r.card) != r
                            || self.current_kinds(r.card) & (64 | crate::cards::BATTLE_KIND)
                                == 0 =>
                    {
                        Some(r)
                    }
                    _ => None,
                })
                .collect();
            for attack in self
                .state
                .attackers
                .iter_mut()
                .chain(&mut self.state.selected_attackers)
            {
                if let Some(CombatDefender::Planeswalker(r) | CombatDefender::Battle(r)) =
                    attack.defender
                    && invalid_defenders.contains(&r)
                {
                    attack.defender = None;
                }
            }
            let batch = self.collect_sba_batch();
            // The failed draw is a witness only until the next state-based check,
            // including when the resulting loss is prohibited or replaced.
            for player in &mut self.state.players {
                if player.attempted_empty_draw {
                    player.attempted_empty_draw = false;
                }
            }
            // The check consumes this interval's deathtouch history, even when
            // indestructible prevents destruction. New entrants start clear.
            // Preserve shared hot rows when there is no history to consume.
            if self.state.objects.has_deathtouch_history() {
                for object in self.state.objects.iter_mut() {
                    object.deathtouch_since_sba = false;
                }
            }
            if !batch.changes_state() {
                return;
            }
            if !batch.groups.is_empty() || !batch.roles.is_empty() {
                self.state.sba_batch = Some(Box::new(batch));
                self.advance_sba_choices();
                return;
            }
            self.commit_sba_batch(batch);
            if self.state.outcome.is_some()
                || self.state.entry_batch.is_some()
                || self.state.replacements.is_some()
            {
                return;
            }
        }
    }

    pub(super) fn visit_legend_choices(
        &self,
        player: Player,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let batch = self.state.sba_batch.as_ref().or_rollback("sba batch");
        let mut offered = std::collections::BTreeSet::new();
        for group in &batch.groups {
            if group.controller == player && group.keep.is_none() {
                // A permanent in multiple groups is selected for the first open group.
                for &object in &group.objects {
                    if offered.insert(object) && emit(Action::KeepLegend { object }) {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub(super) fn keep_legend(&mut self, object: ObjectRef) {
        let batch = self.state.sba_batch.as_mut().or_rollback("sba batch");
        let group = batch
            .groups
            .iter_mut()
            .find(|group| group.keep.is_none() && group.objects.contains(&object))
            .or_rollback("keep legend");
        group.keep = Some(object);
        self.advance_sba_choices();
    }

    pub(super) fn advance_sba_choices(&mut self) {
        let batch = self.state.sba_batch.as_ref().or_rollback("sba batch");
        for player in [self.state.active, self.state.active.other()] {
            if batch
                .groups
                .iter()
                .any(|g| g.controller == player && g.keep.is_none())
            {
                self.state.pending = Pending::Legend { player };
                return;
            }
            if batch
                .roles
                .iter()
                .any(|g| g.controller == player && g.keep.is_none())
            {
                self.state.pending = Pending::Role { player };
                return;
            }
        }
        let batch = *self.state.sba_batch.take().or_rollback("sba batch");
        self.commit_sba_batch(batch);
    }

    fn commit_sba_batch(&mut self, mut batch: SbaBatch) {
        // Player loss looks back before all simultaneous state-based actions
        // (CR 603.10f), including death of the observing permanent.
        let game_loss_replacements = self.choose_game_loss_replacements(&mut batch.lost);
        self.chosen_player_loss_triggers(batch.lost);
        let mut replacements = shield_harness::DestructionReplacements::default();
        for id in batch.destruction_deaths {
            if !self.replace_destruction(
                id,
                shield_harness::DestructionCause::LethalDamage,
                &mut replacements,
            ) {
                batch.deaths.push(id);
            }
        }
        for group in &batch.groups {
            let keep = group
                .keep
                .or_rollback("every legend choice precedes the event");
            batch.deaths.extend(
                group
                    .objects
                    .iter()
                    .filter(|&&object| object != keep)
                    .map(|object| object.card),
            );
        }
        for group in &batch.roles {
            let keep = group
                .keep
                .or_rollback("every Role choice precedes the simultaneous event");
            batch
                .deaths
                .extend(group.objects.iter().filter(|&&r| r != keep).map(|r| r.card));
        }
        batch.deaths.sort_unstable();
        batch.deaths.dedup();
        let mut exiles = [None; 2];
        for player in [self.state.active, self.state.active.other()] {
            let Some(source) = game_loss_replacements[player.index()] else {
                continue;
            };
            let dies = batch.deaths.contains(&source.card) || replacements.sacrifices(source);
            // CR 400.6: the controller chooses the destination when simultaneous
            // instructions move the same permanent to different zones.
            if !dies
                || self
                    .order_game_loss_replacement(player, vec![source], true)
                    .1
                    .or_rollback("game-loss destination")
            {
                exiles[player.index()] = Some(source.card);
            }
        }
        let sources = if batch.deaths.is_empty()
            && replacements.attachments.is_empty()
            && exiles == [None; 2]
        {
            Vec::new()
        } else {
            self.death_trigger_sources()
        };
        let mut sacrifices = linear::IdSet::default();
        for &id in &batch.deaths {
            if !exiles.contains(&Some(id)) && self.saga_sacrifice_required(id) {
                sacrifices.insert(id);
            }
        }
        let life = self.plan_replaced_loss_life(game_loss_replacements);
        let mut events = self.move_destruction_batch(batch.deaths.into(), &replacements, exiles);
        for event in &mut events {
            if sacrifices.contains(event.before.id) {
                event.sacrificed_by = Some(event.before.controller);
            }
        }
        self.food_sacrifice_triggers(&events, &sources);
        for source in batch.detached {
            self.unattach(source);
        }
        // Cancellation belongs to the frozen event, never a newly returned object.
        for (object, pairs) in batch.pairs {
            if self.object_ref(object.card) == object {
                let counters = &mut self.state.objects[object.card as usize].counters;
                // Another simultaneous SBA replacement may already have
                // removed the +1/+1 counters from this exact creature.
                counters.plus_one = counters.plus_one.saturating_sub(pairs);
                counters.minus_one = counters.minus_one.saturating_sub(pairs);
            }
        }
        for id in batch.ceased {
            if matches!(
                self.state.objects[id as usize].copy_kind,
                CopyKind::Card | CopyKind::Spell
            ) {
                self.cease_card_copy(self.object_ref(id));
            } else {
                self.cease_token(id);
            }
        }
        for player in [Player::P0, Player::P1] {
            if batch.completed_dungeons[player.index()] {
                self.complete_dungeon(player);
            }
        }
        self.finish_zone_events(&events, &sources);
        self.state.pending = batch.resume;
        self.commit_replaced_loss_life(life);
        if self.state.outcome.is_none() {
            self.commit_game_losses(batch.lost);
        }
    }
}
