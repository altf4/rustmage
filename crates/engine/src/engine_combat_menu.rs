//! Bound expensive declaration checks independently of the number of
//! pairs. Keep the original order of every row. A raw declaration always
//! narrows both axes before classifying, including outside the indexed menu.
use super::*;
use std::cell::Cell;

// A check can itself read the whole board. In particular an army of fliers
// facing only ground blockers has *no* output to pay for a product of scans.
pub(super) const CLASSES: usize = 64;

#[derive(Default)]
struct Groups {
    first: Vec<CardId>,
    shared: u64,
}

impl Groups {
    fn insert(&mut self, state: &State, id: CardId, interchangeable: bool) -> Option<usize> {
        self.insert_with_reserve(state, id, interchangeable, 0)
    }

    fn insert_with_reserve(
        &mut self,
        state: &State,
        id: CardId,
        interchangeable: bool,
        reserve: usize,
    ) -> Option<usize> {
        if interchangeable
            && let Some(index) = self.first.iter().enumerate().position(|(i, &other)| {
                self.shared & (1 << i) != 0
                    && state.objects[other as usize] == state.objects[id as usize]
            })
        {
            return Some(index);
        }
        let index = self.first.len();
        if index >= CLASSES - reserve {
            return None;
        }
        if interchangeable {
            self.shared |= 1 << index;
        }
        self.first.push(id);
        Some(index)
    }
}

// An indexed lookup consumes an entire output row without materializing
// or visiting its pairs. Combat declarations have no per-action payment.
fn skip_row(skip: &Cell<usize>, len: usize) -> bool {
    if skip.get() < len {
        return false;
    }
    skip.set(skip.get() - len);
    true
}

impl Game {
    /// A noncreature such as an animated land can participate too. Resolve
    /// at most one extra set of type changes. Only genuine candidates
    /// should consume rows needed by printed creatures and defenders.
    pub(super) fn combat_candidate(
        &self,
        id: CardId,
        mask: u16,
        plain: bool,
        extra: &mut usize,
    ) -> bool {
        if self.state.objects[id as usize].card.kind_mask() & mask != 0 {
            return true;
        }
        if plain || *extra == CLASSES {
            return false;
        }
        *extra += 1;
        self.current_kinds(id) & mask != 0
    }

    /// In large combats, indices identify a bounded set of suggestions.
    /// The caller can still name an exact pair using a raw action. Cost
    /// menus signal truncation directly when they exhaust their previews.
    pub(super) fn manual_combat(&self) -> bool {
        matches!(self.state.pending, Pending::Attackers | Pending::Blockers)
            && self.state.objects.battlefield().nth(CLASSES).is_some()
    }

    // Equality of the on-card record only establishes symmetry if no
    // external facts distinguish incarnations. Opt in to plain permanents.
    // New static rules or identity-sensitive declarations don't qualify.
    fn plain_armies(&self) -> bool {
        let s = &self.state;
        s.manifest.is_none()
            && s.combat_rules.as_deref().is_none_or(|rules| {
                // A uniform requirement and a different chooser leave identical
                // unused blockers interchangeable. Unfilled slots identify
                // started attackers, which the block menu never groups.
                s.pending == Pending::Blockers
                    && rules.opposing_block_choices[s.active.other().index()] != 0
                    && *rules
                        == combat_allocations::CombatRulesState {
                            opposing_block_choices: rules.opposing_block_choices,
                            unfilled_blocks: rules.unfilled_blocks,
                            ..Default::default()
                        }
            })
            && s.attachment_sources.is_empty()
            && s.self_granted_abilities.is_none()
            && s.suspected.is_none()
            && s.named_counters.is_none()
            && s.temporary_copies.is_none()
            && s.copy_recipes.is_none()
            && s.roles.as_ref().is_none_or(|r| {
                r.basic_land_types.is_empty()
                    && r.creature_types.is_empty()
                    && r.animations.is_empty()
                    && r.resolved_ability_modifications.is_empty()
                    && r.ability_removal_sources.is_empty()
                    && r.characteristic_sources.is_empty()
                    && r.attached.is_empty()
                    && r.source_linked_effects.is_empty()
                    && r.keyword_effects.is_empty()
                    && r.delved_keywords.is_none()
                    && r.live_static.is_empty()
                    && r.merged.is_none()
                    && r.melded_permanents.is_empty()
                    && r.base_stats.is_empty()
                    && r.until_next_turn_stats.is_empty()
                    && r.stat_subjects.is_empty()
                    && r.harnessed.is_empty()
            })
            && s.objects
                .providers()
                .all(|(_, o)| o.card.static_ability_groups().is_empty())
    }

    pub(super) fn free_block_witnesses(
        &self,
        selected: &blocking::BlockSelections,
        taxes: &combat_restrictions::BlockTaxes,
    ) -> Vec<CardId> {
        // Give possible animation effects the same separate search budget
        // as the optimizer. Untapped lands cannot crowd out later creatures.
        let mut extra = 0;
        let candidates = self
            .state
            .objects
            .rows()
            .enumerate()
            .filter_map(|(index, object)| {
                let id = index as CardId;
                (object.zone == Zone::Battlefield
                    && object.controller != self.state.active
                    && !object.tapped
                    && selected.used(id) == 0
                    && taxes.for_blocker(id) == 0
                    && self.combat_candidate(id, 1, false, &mut extra))
                .then_some(id)
            });
        self.block_witnesses(candidates, None)
    }

    pub(super) fn block_target_witnesses(&self, started: &[bool]) -> Vec<CardId> {
        // An unstarted target may be the last open member of a long row of
        // identical attackers. Keep started targets in the search as well:
        // a menace requirement might already be satisfied only on those.
        let candidates = [false, true].into_iter().flat_map(|occupied| {
            self.state.attackers.iter().filter_map(move |attack| {
                (started[attack.card as usize] == occupied).then_some(attack.card)
            })
        });
        self.block_witnesses(candidates, Some(started))
    }

    /// Probe different evasion profiles and distinct on-card records before
    /// repeated bodies. External grants only affect the probe order. Every
    /// prospective pair still passes the complete live restriction check.
    fn block_witnesses(
        &self,
        candidates: impl Iterator<Item = CardId>,
        started: Option<&[bool]>,
    ) -> Vec<CardId> {
        let mut profiles = [0usize; 64];
        let mut groups = Groups::default();
        let mut counts = [0; CLASSES];
        let plain = self.plain_armies();
        let interchangeable = started.is_none() && plain;
        let mut priority = [Vec::new(), Vec::new(), Vec::new()];
        let mut distinct = Vec::new();
        let mut repeated = Vec::new();
        let mut grants = linear::IdMap::<u8>::default();
        let profile = |keywords: Keywords| {
            u8::from(keywords.contains(Keywords::FLYING))
                | u8::from(keywords.contains(Keywords::REACH)) << 1
                | u8::from(
                    keywords.intersects(Keywords::MENACE.union(Keywords::MIN_THREE_BLOCKERS)),
                ) << 2
                | u8::from(
                    keywords.intersects(Keywords::CANT_BLOCK.union(Keywords::CANT_BE_BLOCKED)),
                ) << 3
                | u8::from(keywords.contains(Keywords::MAX_ONE_BLOCKER)) << 4
        };
        // A full layer-six evaluation already accounts for counters, removal
        // and independent grants. Otherwise index sparse receipts once instead
        // of evaluating every ability provider against every creature.
        let evaluation = self.evaluated_abilities();
        if evaluation.is_none() {
            use crate::cards::StaticAbilityFragment;
            if let Some(roles) = &self.state.roles {
                if let Some(rows) = &roles.delved_keywords {
                    for &(recipient, keywords) in rows {
                        *grants.entry(linear::identity(Some(recipient))) |= profile(keywords);
                    }
                }
                for grant in &roles.keyword_effects {
                    *grants.entry(linear::identity(Some(grant.recipient))) |=
                        profile(grant.keywords.union(grant.rules));
                }
            }
            if let Some(rows) = &self.state.copy_recipes {
                for copy in rows {
                    let extra = copy
                        .recipe
                        .overrides
                        .map_or(Keywords::NONE, |row| row.keywords);
                    *grants.entry(linear::identity(Some(copy.object))) |=
                        profile(copy.recipe.intrinsic_keywords().union(extra));
                }
            }
            for &id in &self.state.attachment_sources {
                let source = &self.state.objects[id as usize];
                if source.zone == Zone::Battlefield
                    && let Some(recipient) = source.attached_to
                {
                    for fragment in source.card.static_fragments() {
                        let keywords = match fragment {
                            StaticAbilityFragment::AttachmentKeywords(keywords) => *keywords,
                            StaticAbilityFragment::AttachmentConditionalBonus { bonus, .. } => {
                                bonus.keywords
                            }
                            _ => continue,
                        };
                        *grants.entry(linear::identity(Some(recipient))) |= profile(keywords);
                    }
                }
            }
        }
        for id in candidates {
            let row = &self.state.objects[id as usize];
            let occupied = started.is_some_and(|slots| slots[id as usize]);
            let keywords = evaluation.as_ref().map_or_else(
                || row.card.keywords().union(row.gained_keywords),
                |layer| layer.result.objects[id as usize].keywords,
            );
            // Only plain rows prove the restriction without a live query.
            // Other rows get a distinct occupied profile; the bounded pair
            // check still validates their actual maximum and minimum.
            if occupied && plain && keywords.contains(Keywords::MAX_ONE_BLOCKER) {
                continue;
            }
            let key = u8::from(occupied) << 5
                | profile(keywords)
                | grants
                    .get(linear::identity(Some(self.object_ref(id))))
                    .copied()
                    .unwrap_or(0);
            let was_distinct = groups.first.len();
            // Three interchangeable unused blockers suffice to witness any
            // supported minimum. Count actual objects, never a presumed copy.
            if let Some(group) = groups.insert(&self.state, id, true)
                && interchangeable
            {
                if counts[group] == 3 {
                    continue;
                }
                counts[group] += 1;
            }
            let count = &mut profiles[key as usize];
            if let Some(tier) = priority.get_mut(*count) {
                tier.push(id);
                *count += 1;
            } else if groups.first.len() != was_distinct {
                distinct.push(id);
            } else if repeated.len() < CLASSES {
                repeated.push(id);
            }
        }
        priority
            .into_iter()
            .flatten()
            .chain(distinct)
            .chain(repeated)
            .take(CLASSES)
            .collect()
    }

    pub(super) fn visit_block_pairs(
        &self,
        pair: Option<(CardId, CardId)>,
        taxes: &combat_restrictions::BlockTaxes,
        selected_cost: u32,
        fundable: &mut dyn FnMut(u32) -> bool,
        skip: &Cell<usize>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let s = &self.state;
        let plain = pair.is_none() && self.plain_armies();
        let actual = blocking::BlockSelections::from_pairs(&s.selected_blocks);
        let mut reserved = self.reserved_block_pairs(&actual);
        let mut selected_cost = selected_cost;
        let mut reserved_index = None;
        let prefix = if reserved.is_empty() {
            s.selected_blocks.as_slice()
        } else {
            let mut payers = linear::IdSet::default();
            for &(id, _) in &reserved {
                if actual.used(id) == 0 && payers.insert(id) {
                    selected_cost = selected_cost
                        .checked_add(taxes.for_blocker(id))
                        .capacity("block tax exhausted");
                }
            }
            reserved.extend(s.selected_blocks.iter().copied());
            reserved_index = Some(blocking::BlockSelections::from_pairs(&reserved));
            &reserved[..]
        };
        let selected = reserved_index.as_ref().unwrap_or(&actual);
        let prefix = blocking::BlockPrefix {
            pairs: prefix,
            selected,
            taxes,
            cost: selected_cost,
        };
        let rules = ability_evaluation::static_combat_requirements(self);
        let mut all_allowed = [None; CLASSES];
        let mut started = legality_work::table(false, s.objects.len());
        for &(_, a) in &s.selected_blocks {
            started[a as usize] = true;
        }
        let mut attackers = Groups::default();
        let mut members = Vec::new();
        // Reserve the same target classes used by the forced-block proof
        // before listing actions in their original declaration order. Raw
        // lookup still validates the exact named pair, even outside the menu.
        let mut preferred = linear::IdMap::default();
        let prioritize = pair.is_none()
            && s.attackers.len() > CLASSES
            && self.block_declaration_chooser() != s.active.other();
        if prioritize {
            for id in self.block_target_witnesses(&started) {
                if let Some(index) = attackers.insert(s, id, plain && !started[id as usize]) {
                    *preferred.entry(u128::from(id)) = index;
                }
            }
        }
        for a in &s.attackers {
            if pair.is_some_and(|(_, id)| id != a.card) {
                continue;
            }
            let occupied = started[a.card as usize];
            if prioritize && let Some(&index) = preferred.get(u128::from(a.card)) {
                members.push((index, a.card));
            } else if (!prioritize || !occupied)
                && let Some(index) = attackers.insert(s, a.card, plain && !occupied)
            {
                members.push((index, a.card));
            }
        }
        if members.is_empty() {
            return false;
        }
        // Share provider and equipment indexes across this visit only when a
        // blocker restriction actually consults live power or toughness.
        let query = std::cell::LazyCell::new(|| self.characteristic_query());
        // Keep room for the exact witnesses used to reject a premature
        // finish. They still pass all the ordinary pair and bundle checks.
        // Reserve slots without reordering the emitted blocker rows.
        let reserve = pair.is_none()
            && s.objects.len() > CLASSES
            && self.block_declaration_chooser() != s.active.other();
        let witnesses =
            reserve.then(|| linear::IdSet::cards(&self.free_block_witnesses(selected, taxes)));
        let mut remaining = witnesses.as_ref().map_or(0, linear::IdSet::len);
        let mut blockers = Groups::default();
        let mut rows: Vec<Vec<CardId>> = Vec::new();
        let mut extra = 0;
        for (i, b) in s.objects.battlefield() {
            let blocker = i as CardId;
            if pair.is_some_and(|(id, _)| id != blocker)
                || b.controller != s.active.other()
                || b.tapped
            {
                continue;
            }
            if witnesses.as_ref().is_some_and(|ids| ids.contains(blocker)) {
                remaining -= 1;
            } else if pair.is_none() && !self.combat_candidate(blocker, 1, plain, &mut extra) {
                continue;
            }
            let used = actual.used(blocker);
            if used != 0 && used >= self.blocker_capacity(blocker) {
                continue;
            }
            let Some(index) =
                blockers.insert_with_reserve(s, blocker, plain && used == 0, remaining)
            else {
                continue;
            };
            if index == rows.len() {
                let mut allowed = [false; CLASSES];
                if self.can_be_blocker_with(blocker, || query.stats(blocker)) {
                    for (j, &attacker) in attackers.first.iter().enumerate() {
                        if let Some(defenders) = rules.all_defenders(attacker) {
                            allowed[j] = if started[attacker as usize] {
                                !actual.contains(blocker, attacker)
                            } else {
                                *all_allowed[j].get_or_insert_with(|| {
                                    self.can_start_all_blocks(attacker, defenders, prefix, fundable)
                                })
                            };
                            continue;
                        }
                        allowed[j] = (reserved_index.is_none()
                            || selected.used(blocker) < self.blocker_capacity(blocker))
                            && (used == 0 || !selected.contains(blocker, attacker))
                            && self.can_block_eligible_pair(blocker, attacker)
                            && self
                                .minimum_block_declaration_with(blocker, attacker, prefix, fundable)
                                .is_some_and(&mut *fundable);
                    }
                }
                rows.push(
                    members
                        .iter()
                        .filter_map(|&(j, a)| allowed[j].then_some(a))
                        .collect(),
                );
            }
            let row = &rows[index];
            if !skip_row(skip, row.len())
                && row
                    .iter()
                    .any(|&attacker| emit(Action::Block { blocker, attacker }))
            {
                return true;
            }
        }
        false
    }

    // Both the pair menu and completed declarations can use this
    // bounded inventory. Occupied single-attacker slots are unavailable.
    pub(super) fn attack_defenders(
        &self,
        actor: Player,
        proposed: Option<&Action>,
        plain: bool,
    ) -> (Vec<CombatDefender>, Vec<CombatDefender>) {
        let s = &self.state;
        let mut battles = Vec::new();
        let mut walkers = Vec::new();
        let attackable = self.attackable_battles(actor);
        // Skip occupied slots before counting suggestions. A later free
        // planeswalker can be the sole legal target of a required attack.
        let mut occupied = linear::IdSet::default();
        for attack in &s.selected_attackers {
            if let Some(CombatDefender::Planeswalker(walker)) = attack.defender {
                occupied.insert(linear::identity(Some(walker)));
            }
        }
        let query = std::cell::LazyCell::new(|| self.characteristic_query());
        let mut extra = 0;
        for (i, o) in s.objects.battlefield() {
            let id = i as CardId;
            let r = self.object_ref(id);
            // Keep separate limits so a full row of protected walkers
            // never hides a legal Siege, or vice versa.
            let battle = battles.len() < CLASSES
                && attackable.contains(id)
                && proposed
                    .is_none_or(|a| matches!(a,Action::AttackBattle{defender,..} if *defender==r));
            let walker = walkers.len() < CLASSES
                && o.controller == actor.other()
                && proposed.is_none_or(
                    |a| matches!(a,Action::AttackPlaneswalker{defender,..} if *defender==r),
                )
                && (proposed.is_some() || self.combat_candidate(id, 64, plain, &mut extra));
            if battle {
                battles.push(CombatDefender::Battle(r));
            }
            if walker
                && self.current_kinds(id) & 64 != 0
                && (!occupied.contains(linear::identity(Some(r)))
                    || !query.walker_has_attack_limit(id))
            {
                walkers.push(CombatDefender::Planeswalker(r));
            }
            if walkers.len() == CLASSES && battles.len() == attackable.len().min(CLASSES) {
                break;
            }
        }
        (battles, walkers)
    }

    pub(super) fn visit_attack_pairs(
        &self,
        actor: Player,
        proposed: Option<&Action>,
        skip: &Cell<usize>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let s = &self.state;
        let named = match proposed {
            Some(
                Action::Attack { card }
                | Action::AttackPlaneswalker { card, .. }
                | Action::AttackBattle { card, .. },
            ) => Some(*card),
            Some(_) => return false,
            None => None,
        };
        let mut selected = legality_work::table(false, s.objects.len());
        for attack in &s.selected_attackers {
            selected[attack.card as usize] = true;
        }
        let plain = proposed.is_none() && self.plain_armies();
        let check_completion = self.check_attack_choice_now(actor);
        let check_tax = self.has_source_declaration_tax(actor);
        let (battles, walkers) = self.attack_defenders(actor, proposed, plain);
        let restrictions = (named.is_none() && self.manual_combat())
            .then(|| ability_evaluation::static_combat_requirements(self));
        let alternatives = combat_restrictions::AttackAlternatives::default();
        let reserved = restrictions
            .as_ref()
            .map(|_| self.reserved_attack_candidates(actor, &alternatives, &selected))
            .filter(|ids| ids.len() != 0);
        let mut remaining = reserved.as_ref().map_or(0, linear::IdSet::len);
        let mut attackers = Groups::default();
        let mut rows: Vec<Vec<CombatDefender>> = Vec::new();
        let mut extra = 0;
        for (i, used) in selected.into_iter().enumerate() {
            let card = i as CardId;
            let object = &s.objects[i];
            if used
                || named.is_some_and(|n| n != card)
                || object.zone != Zone::Battlefield
                || object.controller != actor
                || object.tapped
                || restrictions.as_ref().is_some_and(|rules| {
                    !rules.permits_defender(card, actor.other())
                        || !s.selected_attackers.is_empty() && rules.only_alone.contains(card)
                })
            {
                continue;
            }
            if reserved.as_ref().is_some_and(|ids| ids.contains(card)) {
                remaining -= 1;
            } else if named.is_none() && !self.combat_candidate(card, 1, plain, &mut extra) {
                continue;
            }
            let Some(index) = attackers.insert_with_reserve(
                s,
                card,
                plain && !check_completion && !check_tax,
                remaining,
            ) else {
                continue;
            };
            if index == rows.len() {
                let mut row = Vec::new();
                if self.can_declare_attacker(actor, card) {
                    let player = proposed
                        .is_none_or(|a| matches!(a, Action::Attack { .. }))
                        .then_some(CombatDefender::Player(actor.other()));
                    // Without a requirement witness, the preview taps the
                    // same creatures for each defender in one cost class.
                    let mut funding_by_defender = [None; 3];
                    for target in player
                        .into_iter()
                        .chain(battles.iter().chain(&walkers).copied())
                    {
                        if !self.can_attack_defender(card, target) {
                            continue;
                        }
                        let allowed = if check_completion {
                            self.attack_choice_extendable(actor, card, target, &alternatives)
                        } else if check_tax {
                            let class = match target {
                                CombatDefender::Player(_) => 0,
                                CombatDefender::Planeswalker(_) => 1,
                                CombatDefender::Battle(_) => 2,
                            };
                            *funding_by_defender[class].get_or_insert_with(|| {
                                self.attack_cost_with_selection_fundable(actor, card, target)
                            })
                        } else {
                            true
                        };
                        if allowed {
                            row.push(target);
                        }
                    }
                }
                rows.push(row);
            }
            let row = &rows[index];
            if skip_row(skip, row.len()) {
                continue;
            }
            for &target in row {
                if emit(match target {
                    CombatDefender::Player(_) => Action::Attack { card },
                    CombatDefender::Battle(defender) => Action::AttackBattle { card, defender },
                    CombatDefender::Planeswalker(defender) => {
                        Action::AttackPlaneswalker { card, defender }
                    }
                }) {
                    return true;
                }
            }
        }
        false
    }
}
