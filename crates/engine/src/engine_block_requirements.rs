//! Block requirements use a bounded table of progress counters. A row is
//! always a complete assignment of the blockers processed so far. No walk
//! over assignments, combinations of menace attackers, or residual graph.
use super::blocking::BlockSelections;
use super::*;
use crate::cards::{CREATURE_TYPES, CreatureType};
use ability_world::CharacteristicWorld;
use subtypes::CreatureTypeSet;

// The pair predicate can itself read the whole board. Bound *calls* to it,
// including the case in which every candidate fails. A larger declaration
// remains the player's choice. Never reject a prefix using a partial maximum.
const MAX_BLOCKERS: usize = 64;
const MAX_PAIRS: usize = 192;
const MAX_TARGETS: usize = 8;
const MAX_ROWS: usize = 256;

// A live static check can inspect the entire board. Count uncertain
// effects against the alternative and in favor of a submitted declaration.
// This lets us reject only a declaration that a known legal one beats.
struct StaticChecks {
    remaining: usize,
    uncertain: bool,
    upper: bool,
}

impl StaticChecks {
    fn new(upper: bool) -> Self {
        Self {
            remaining: MAX_PAIRS,
            uncertain: false,
            upper,
        }
    }

    fn applies(&mut self, active: impl FnOnce() -> bool) -> bool {
        if self.remaining == 0 {
            self.uncertain = true;
            return self.upper;
        }
        self.remaining -= 1;
        active()
    }
}

type TypeWeights = legality_work::Rows<(CreatureType, usize)>;

struct QualifiedBlocks {
    by_attacker: linear::IdMap<TypeWeights>,
    required_types: [bool; CREATURE_TYPES.len()],
}

impl QualifiedBlocks {
    fn relevant(&self, types: CreatureTypeSet) -> bool {
        types.indices().any(|index| self.required_types[index])
    }

    fn weights(&self, attacker: CardId) -> &[(CreatureType, usize)] {
        self.by_attacker
            .get(u128::from(attacker))
            .map_or(&[], |rows| rows.as_slice())
    }
}

enum BlockTargetCandidates {
    Started,
    Ordinary,
    RemainingQualified,
}

struct LureGroup {
    attacker: CardId,
    minimum: usize,
    maximum: usize,
    eligible: Vec<(CardId, CardId)>,
}

struct TargetProgress<'a> {
    card: CardId,
    late: bool,
    minimum: usize,
    one: bool,
    weight: usize,
    stride: usize,
    qualified: &'a [(CreatureType, usize)],
}

impl TargetProgress<'_> {
    fn count(&self, row: usize) -> usize {
        row / self.stride % (self.minimum + 1)
    }

    fn qualified_bits(&self, types: CreatureTypeSet) -> usize {
        self.qualified
            .iter()
            .enumerate()
            .fold(0, |bits, (index, &(kind, _))| {
                bits | (usize::from(types.contains_type(kind)) << index)
            })
    }

    fn qualified_score(&self, bits: usize) -> usize {
        self.qualified
            .iter()
            .enumerate()
            .filter(|(index, _)| bits & (1 << index) != 0)
            .map(|(_, &(_, weight))| weight)
            .sum()
    }

    fn qualified_stride(&self) -> usize {
        self.stride * (self.minimum + 1)
    }

    fn advance(&self, row: usize, qualifiers: usize) -> Option<(usize, usize)> {
        let count = self.count(row);
        if self.one && count != 0 {
            return None;
        }
        let stride = self.qualified_stride();
        let new_qualifiers = qualifiers & !(row / stride);
        let next =
            row + (if count < self.minimum { self.stride } else { 0 }) + new_qualifiers * stride;
        Some((
            next,
            if count == 0 { self.weight } else { 0 } + self.qualified_score(new_qualifiers),
        ))
    }
}

#[derive(Clone, Copy)]
struct Score {
    // The weight of an actual structurally legal declaration.
    possible: Option<usize>,
    // False when additional pairings are left to the player.
    complete: bool,
}

// Zero blocks, an allowed singleton, a singleton needing company, two or more.
type Company = [Option<usize>; 4];

fn add_block(
    from: Company,
    to: &mut Company,
    already_blocking: bool,
    needs_company: bool,
    score: usize,
) {
    for (i, current) in from.into_iter().enumerate() {
        if let Some(current) = current {
            let index = if already_blocking {
                i
            } else if i == 0 {
                1 + usize::from(needs_company)
            } else {
                3
            };
            to[index] = to[index].max(Some(current + score));
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(in crate::engine) fn block_declaration_chooser(&self) -> Player {
        let defender = self.state.active.other();
        if self.opposing_block_choices(defender) > 0 {
            defender.other()
        } else {
            defender
        }
    }

    fn opposing_block_choices(&self, defender: Player) -> usize {
        self.state
            .combat_rules
            .as_ref()
            .map_or(0, |rules| rules.opposing_block_choices[defender.index()])
    }

    fn any_block_requirement(&self) -> bool {
        self.state.combat_rules.as_ref().is_some_and(|rules| {
            rules.opposing_block_choices[self.state.active.other().index()] != 0
                || !rules.must_be_blocked.is_empty()
                || !rules.all_blockers_required.is_empty()
                || !rules.creature_requirements.is_empty()
        }) || self
            .state
            .static_sources
            .iter()
            .copied()
            .chain(self.state.attackers.iter().map(|a| a.card))
            .any(|source| {
                self.state.objects[source as usize]
                    .card
                    .static_fragments()
                    .any(|fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::MustBeBlocked
                                | StaticAbilityFragment::AttachedAttackerMustBeBlocked
                                | StaticAbilityFragment::AttachedAttackerMustBeBlockedByAll
                                | StaticAbilityFragment::AttachedAttackerMustBeBlockedByType(_)
                                | StaticAbilityFragment::BlocksEachCombat
                                | StaticAbilityFragment::AttachedCreatureBlocksEachCombat
                                | StaticAbilityFragment::MustBeBlockedByAll
                        )
                    })
            })
    }

    fn printed_block_requirement(&self, id: CardId, checks: &mut StaticChecks) -> bool {
        let applies = |fragment: &StaticAbilityFragment| {
            matches!(fragment, StaticAbilityFragment::MustBeBlocked)
        };
        self.state.objects[id as usize]
            .card
            .static_fragments()
            .any(applies)
            && checks.applies(|| {
                self.characteristic_query()
                    .continuous_fragment_available(id, applies)
            })
    }

    fn attachment_requires_block(
        &self,
        source: CardId,
        recipient: ObjectRef,
        checks: &mut StaticChecks,
    ) -> bool {
        use ability_world::CharacteristicWorld;
        let applies = |fragment: &StaticAbilityFragment| {
            matches!(
                fragment,
                StaticAbilityFragment::AttachedAttackerMustBeBlocked
            )
        };
        let object = &self.state.objects[source as usize];
        object.attached_to == Some(recipient)
            && object.card.static_fragments().any(applies)
            && checks.applies(|| {
                let query = self.characteristic_query();
                query.is_equipment(source)
                    && query.attached(self.object_ref(source), recipient.card)
                    && query.continuous_fragment_available(source, applies)
            })
    }

    fn qualified_block_requirements(
        &self,
        checks: &mut StaticChecks,
        query: &characteristic_query::CharacteristicQuery<'_>,
    ) -> QualifiedBlocks {
        let mut requirements = QualifiedBlocks {
            by_attacker: linear::IdMap::default(),
            required_types: [false; CREATURE_TYPES.len()],
        };
        let mut type_rows = linear::IdMap::<Option<usize>>::default();
        let mut attacking = linear::IdSet::default();
        for attacker in &self.state.attackers {
            attacking.insert(attacker.card);
        }
        for &source in &self.state.static_sources {
            let object = &self.state.objects[source as usize];
            let Some(attacker) = object.attached_to else {
                continue;
            };
            if !attacking.contains(attacker.card) || self.object_ref(attacker.card) != attacker {
                continue;
            }
            for (index, group) in query
                .definition(source)
                .static_ability_groups()
                .iter()
                .enumerate()
            {
                if !group.fragments.iter().any(|fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::AttachedAttackerMustBeBlockedByType(_)
                    )
                }) || !checks.applies(|| {
                    query.is_equipment(source)
                        && query.attached(self.object_ref(source), attacker.card)
                        && query.continuous_group_available(self.object_ref(source), index, group)
                }) {
                    continue;
                }
                let weights = requirements.by_attacker.entry(u128::from(attacker.card));
                for fragment in group.fragments {
                    let StaticAbilityFragment::AttachedAttackerMustBeBlockedByType(kind) =
                        *fragment
                    else {
                        continue;
                    };
                    let kind_index = kind.index();
                    requirements.required_types[kind_index] = true;
                    // Keep the first provider's position for each type on this attacker.
                    let key = (u128::from(attacker.card) << u64::BITS) | kind_index as u128;
                    let position = type_rows.entry(key);
                    if let Some(index) = *position {
                        weights[index].1 += 1;
                    } else {
                        *position = Some(weights.len());
                        weights.push((kind, 1));
                    }
                }
            }
        }
        requirements
    }

    fn selected_block_types(
        &self,
        selected: &[(CardId, CardId)],
        qualified: &QualifiedBlocks,
        query: &characteristic_query::CharacteristicQuery<'_>,
    ) -> linear::IdMap<CreatureTypeSet> {
        let mut by_attacker = linear::IdMap::<CreatureTypeSet>::default();
        let mut by_blocker = linear::IdMap::<CreatureTypeSet>::default();
        for &(blocker, attacker) in legality_work::rows(selected) {
            if qualified.weights(attacker).is_empty() {
                continue;
            }
            let types = by_blocker
                .get(u128::from(blocker))
                .copied()
                .unwrap_or_else(|| {
                    let types = query
                        .subtypes(blocker)
                        .creature_type_set(query.definition(blocker));
                    *by_blocker.entry(u128::from(blocker)) = types;
                    types
                });
            by_attacker.entry(u128::from(attacker)).union(types);
        }
        by_attacker
    }

    #[cfg(feature = "test-support")]
    pub(in crate::engine) fn block_requirement_weight(&self, id: CardId) -> usize {
        self.target_requirement_weight(id, &mut StaticChecks::new(false))
    }

    fn target_requirement_weight(&self, id: CardId, checks: &mut StaticChecks) -> usize {
        let recipient = self.object_ref(id);
        let attached = if self
            .state
            .attackers
            .iter()
            .any(|attacker| attacker.card == id)
        {
            self.state
                .static_sources
                .iter()
                .filter(|&&source| self.attachment_requires_block(source, recipient, checks))
                .count()
        } else {
            0
        };
        usize::from(self.printed_block_requirement(id, checks))
            + attached
            + self.state.combat_rules.as_ref().map_or(0, |rules| {
                rules
                    .must_be_blocked
                    .iter()
                    .filter(|&&r| r == recipient)
                    .count()
            })
    }

    fn intrinsic_block_requirements(
        &self,
        id: CardId,
        attacking: bool,
        checks: &mut StaticChecks,
    ) -> usize {
        use crate::cards::StaticAbilityFragment;
        let object = &self.state.objects[id as usize];
        if object.zone != Zone::Battlefield {
            return 0;
        }
        let query = std::cell::OnceCell::new();
        // A requirement applies once to each blocker, including a late entrant
        // or one with no printed abilities. Multiple activations add weight.
        let global = if attacking {
            ability_evaluation::static_combat_requirements(self)
                .attached_lure_count(self.object_ref(id))
        } else {
            self.opposing_block_choices(object.controller)
                + ability_evaluation::static_combat_requirements(self)
                    .attached_block_count(self.object_ref(id))
        };
        global
            + object
                .card
                .static_ability_groups()
                .iter()
                .enumerate()
                .filter(|(index, group)| {
                    group.fragments.iter().any(|fragment| {
                        matches!(
                            (attacking, fragment),
                            (false, StaticAbilityFragment::BlocksEachCombat)
                                | (true, StaticAbilityFragment::MustBeBlockedByAll)
                        )
                    }) && checks.applies(|| {
                        query
                            .get_or_init(|| self.characteristic_query())
                            .continuous_group_available(self.object_ref(id), *index, group)
                    })
                })
                .count()
    }

    fn blocker_requirement_weight(&self, blocker: CardId, checks: &mut StaticChecks) -> usize {
        self.intrinsic_block_requirements(blocker, false, checks)
            + self.state.combat_rules.as_ref().map_or(0, |rules| {
                let blocker = self.object_ref(blocker);
                rules
                    .creature_requirements
                    .iter()
                    .filter(|row| {
                        row.require_block && row.blocker == blocker && row.attacker.is_none()
                    })
                    .count()
            })
    }

    fn pair_block_requirement_weight(
        &self,
        blocker: CardId,
        attacker: CardId,
        checks: &mut StaticChecks,
    ) -> usize {
        self.intrinsic_block_requirements(attacker, true, checks)
            + self.state.combat_rules.as_ref().map_or(0, |rules| {
                let blocker = self.object_ref(blocker);
                let attacker = self.object_ref(attacker);
                rules
                    .creature_requirements
                    .iter()
                    .filter(|row| {
                        row.require_block
                            && row.blocker == blocker
                            && row.attacker == Some(attacker)
                    })
                    .count()
                    + rules
                        .all_blockers_required
                        .iter()
                        .filter(|&&row| row == attacker)
                        .count()
            })
    }
}

#[derive(Clone, Copy)]
struct AllowedPaidBlockers<'a> {
    taxes: &'a combat_restrictions::BlockTaxes,
    selected: &'a BlockSelections,
    additional: &'a [CardId],
}

impl AllowedPaidBlockers<'_> {
    fn permits(self, blocker: CardId) -> bool {
        self.taxes.for_blocker(blocker) == 0
            || self.selected.used(blocker) != 0
            || legality_work::rows(self.additional).contains(&blocker)
    }
}

impl Game {
    fn block_score(
        &self,
        selected: &[(CardId, CardId)],
        paid: Option<AllowedPaidBlockers<'_>>,
    ) -> Score {
        let mut counts = legality_work::table(0usize, self.state.objects.len());
        if selected.len() > MAX_BLOCKERS {
            return Score {
                possible: None,
                complete: false,
            };
        }
        let selections = BlockSelections::from_pairs(selected);
        let mut seen = linear::IdSet::default();
        let mut checks = StaticChecks::new(false);
        let query = self.characteristic_query();
        let qualified = self.qualified_block_requirements(&mut checks, &query);
        let selected_types = self.selected_block_types(selected, &qualified, &query);
        let mut score = 0;
        for &(blocker, attacker) in selected {
            if seen.insert(blocker) {
                score += self.blocker_requirement_weight(blocker, &mut checks);
            }
            let n = &mut counts[attacker as usize];
            if *n == 0 {
                score += self.target_requirement_weight(attacker, &mut checks);
            }
            *n += 1;
            score += self.pair_block_requirement_weight(blocker, attacker, &mut checks);
        }
        let mut complete = true;
        let mut blockers = Vec::new();
        let mut inspected = 0;
        let mut extra = 0;
        // Put potential qualified witnesses before ordinary rows so a large
        // unrelated army cannot hide its only eligible typed blocker.
        let has_qualified = !qualified.by_attacker.values().is_empty();
        'inventory: for subtype_priority in [true, false] {
            if subtype_priority && !has_qualified {
                continue;
            }
            for (i, o) in legality_work::rows(&self.state.objects).iter().enumerate() {
                if paid.is_some_and(|allowed| !allowed.permits(i as CardId))
                    || o.zone != Zone::Battlefield
                    || o.tapped
                    || o.controller == self.state.active
                {
                    continue;
                }
                let blocker = i as CardId;
                let types = if has_qualified {
                    query
                        .subtypes(blocker)
                        .creature_type_set(query.definition(blocker))
                } else {
                    CreatureTypeSet::default()
                };
                if subtype_priority != qualified.relevant(types) {
                    continue;
                }
                // Noncreatures must not hide an ordinary blocker later in the
                // list. Check a bounded set for animation.
                if o.card.kind_mask() & 1 == 0 && extra == MAX_BLOCKERS {
                    complete = false;
                    continue;
                }
                if !self.combat_candidate(blocker, 1, false, &mut extra) {
                    continue;
                }
                let used = selections.used(blocker);
                let capacity = self.blocker_capacity(blocker).saturating_sub(used);
                if capacity == 0 {
                    continue;
                }
                if inspected == MAX_BLOCKERS {
                    complete = false;
                    break 'inventory;
                }
                inspected += 1;
                if self.can_be_blocker_with(blocker, || query.stats(blocker)) {
                    blockers.push((blocker, used, capacity, types));
                }
            }
        }
        let limit = MAX_TARGETS.min(MAX_PAIRS / blockers.len().max(1));
        let mut targets = Vec::new();
        let mut rows = 1;
        let mut start = 0;
        // Keep the original prefix, including every started bundle. Reserve a
        // second bounded set of pair checks for required subtype targets that
        // the ordinary prefix did not reach. Late target and pair weights
        // spend their own static checks, so the earlier targets and shared
        // blocker weights keep their original relative check order and budget.
        let mut late_checks = StaticChecks::new(false);
        let mut considered = linear::IdSet::default();
        let mut visited = 0;
        for candidate_kind in [
            BlockTargetCandidates::Started,
            BlockTargetCandidates::Ordinary,
            BlockTargetCandidates::RemainingQualified,
        ] {
            let additional = matches!(candidate_kind, BlockTargetCandidates::RemainingQualified);
            if additional && !has_qualified {
                continue;
            }
            let limit = if additional {
                MAX_TARGETS.min(visited + limit)
            } else {
                limit
            };
            for a in legality_work::rows(&self.state.attackers) {
                let n = counts[a.card as usize];
                let required = qualified.weights(a.card);
                let eligible = match candidate_kind {
                    BlockTargetCandidates::Started => n != 0,
                    BlockTargetCandidates::Ordinary => n == 0,
                    BlockTargetCandidates::RemainingQualified => {
                        n == 0 && !required.is_empty() && !considered.contains(a.card)
                    }
                };
                if !eligible {
                    continue;
                }
                if visited >= limit {
                    if n != 0 {
                        return Score {
                            possible: None,
                            complete: false,
                        };
                    }
                    break;
                }
                visited += 1;
                let minimum = self.complete_block_minimum(a.card);
                let one = self.attacker_at_most_one_blocker(a.card);
                if one && (minimum > 1 || n > 1) {
                    if n > 0 {
                        return Score {
                            possible: None,
                            complete: true,
                        };
                    }
                    considered.insert(a.card);
                    continue;
                }
                let new_rows = 1usize
                    .checked_shl(required.len() as u32)
                    .and_then(|states| states.checked_mul(minimum + 1))
                    .and_then(|states| states.checked_mul(rows))
                    .filter(|&total| total <= MAX_ROWS);
                let Some(new_rows) = new_rows else {
                    if n != 0 {
                        return Score {
                            possible: None,
                            complete: false,
                        };
                    }
                    if additional {
                        continue;
                    }
                    break;
                };
                considered.insert(a.card);
                let target_checks = if additional {
                    &mut late_checks
                } else {
                    &mut checks
                };
                let progress = TargetProgress {
                    card: a.card,
                    late: additional,
                    minimum,
                    one,
                    weight: self.target_requirement_weight(a.card, target_checks),
                    stride: rows,
                    qualified: required,
                };
                let bits = selected_types
                    .get(u128::from(a.card))
                    .map_or(0, |&types| progress.qualified_bits(types));
                score += progress.qualified_score(bits);
                start += n.min(minimum) * rows + bits * progress.qualified_stride();
                targets.push(progress);
                rows = new_rows;
            }
        }
        complete &= considered.len() == self.state.attackers.len();
        let company = match selections.distinct_count() {
            0 => 0,
            1 => 1 + usize::from(self.combat_requires_company(selected[0].0)),
            _ => 3,
        };
        let mut current = legality_work::table([None; 4], rows);
        let mut next = current.clone();
        current[start][company] = Some(score);
        for (blocker, used, capacity, types) in blockers {
            let company = self.combat_requires_company(blocker);
            let blocker_weight = if used == 0 {
                self.blocker_requirement_weight(blocker, &mut checks)
            } else {
                0
            };
            let eligible: Vec<_> = targets
                .iter()
                .filter(|target| {
                    !selections.contains(blocker, target.card)
                        && self.can_block_eligible_pair(blocker, target.card)
                })
                .map(|target| {
                    let target_checks = if target.late {
                        &mut late_checks
                    } else {
                        &mut checks
                    };
                    (
                        target,
                        self.pair_block_requirement_weight(blocker, target.card, target_checks),
                        target.qualified_bits(types),
                    )
                })
                .collect();
            next.copy_from_slice(&current); // Declining any additional block.
            if capacity > 2 && eligible.len() > 2 {
                // Track how many different attackers this blocker has covered.
                // Visit each attacker once, preserving the original declaration
                // score until the blocker's first assignment (including taxes).
                let slots = capacity.min(eligible.len());
                legality_work::charge(rows * eligible.len() * slots);
                let mut layers = legality_work::table([None; 4], rows * (slots + 1));
                layers[..rows].copy_from_slice(&current);
                for (index, &(target, weight, qualifiers)) in eligible.iter().enumerate() {
                    for n in (0..=index.min(slots - 1)).rev() {
                        for row in 0..rows {
                            let Some((to, first)) = target.advance(row, qualifiers) else {
                                continue;
                            };
                            let from = layers[n * rows + row];
                            let out = &mut layers[(n + 1) * rows + to];
                            let bonus = if n == 0 { blocker_weight } else { 0 };
                            add_block(
                                from,
                                out,
                                used != 0 || n != 0,
                                company,
                                weight + first + bonus,
                            );
                        }
                    }
                }
                for layer in layers[rows..].chunks_exact(rows) {
                    for (to, from) in next.iter_mut().zip(layer) {
                        for (slot, &score) in to.iter_mut().zip(from) {
                            *slot = (*slot).max(score);
                        }
                    }
                }
                std::mem::swap(&mut next, &mut current);
                continue;
            }
            let capacity = capacity.min(eligible.len());
            if capacity == 2 {
                legality_work::charge(rows * eligible.len() * eligible.len());
            }
            for (index, &(target, pair, qualifiers)) in eligible.iter().enumerate() {
                for (row, &from) in current.iter().enumerate() {
                    let Some((to, first)) = target.advance(row, qualifiers) else {
                        continue;
                    };
                    add_block(
                        from,
                        &mut next[to],
                        used != 0,
                        company,
                        blocker_weight + pair + first,
                    );
                    if capacity != 2 {
                        continue;
                    }
                    for &(other, weight, other_qualifiers) in &eligible[index + 1..] {
                        if let Some((both, second)) = other.advance(to, other_qualifiers) {
                            add_block(
                                from,
                                &mut next[both],
                                used != 0,
                                company,
                                blocker_weight + pair + first + weight + second,
                            );
                        }
                    }
                }
            }
            std::mem::swap(&mut next, &mut current);
        }
        let possible = current
            .into_iter()
            .enumerate()
            .filter_map(|(i, choices)| {
                if targets.iter().any(|t| {
                    let count = t.count(i);
                    count != 0 && count < t.minimum
                }) {
                    return None;
                }
                choices[0].max(choices[1]).max(choices[3])
            })
            .max();
        Score {
            possible,
            complete: complete && !checks.uncertain && !late_checks.uncertain,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    #[cfg(feature = "test-support")]
    pub(super) fn maximum_weighted_block_requirements(
        &self,
        selected: &[(CardId, CardId)],
    ) -> Option<usize> {
        self.block_score(selected, None).possible
    }

    pub(in crate::engine) fn block_requirements_preserved(
        &self,
        prefix: &[(CardId, CardId)],
        proposed: Option<(CardId, CardId)>,
        taxes: &combat_restrictions::BlockTaxes,
        prefix_cost: u32,
        fundable: &mut dyn FnMut(u32) -> bool,
    ) -> bool {
        if !self.any_block_requirement() || taxes.uniform != 0 && !taxes.has_source_tax() {
            return true;
        }
        let mut selected = legality_work::rows(prefix).to_vec();
        selected.extend(proposed);
        let payers = taxes.any().then(|| BlockSelections::from_pairs(&selected));
        let allowed = payers.as_ref().map(|selected| AllowedPaidBlockers {
            taxes,
            selected,
            additional: &[],
        });
        let global = self.block_score(&[], allowed);
        if !global.complete {
            return true;
        }
        let extension = self.block_score(&selected, allowed);
        if !extension.complete || extension.possible == global.possible {
            return true;
        }
        let Some(allowed) = allowed else {
            return false;
        };

        // The prefix may leave a required block to a creature this player
        // elects to pay for later. Check both its additional mana and the
        // optimizer's exact witness for the same voluntary group.
        let mut payable_completion = |additional: &[CardId], total| {
            if !fundable(total) {
                return false;
            }
            let expanded = Some(AllowedPaidBlockers {
                additional,
                ..allowed
            });
            let extension = self.block_score(&selected, expanded);
            extension.complete
                && extension.possible >= global.possible
                && extension.possible.is_some()
                && {
                    let maximum = self.block_score(&[], expanded);
                    maximum.complete && maximum.possible == extension.possible
                }
        };
        const GROUP: usize = 6;
        let mut candidates = Vec::new();
        for id in taxes.source_blockers().take(MAX_BLOCKERS) {
            if allowed.selected.used(id) != 0 || !self.can_be_blocker(id) {
                continue;
            }
            let additional = taxes.for_blocker(id);
            if payable_completion(
                &[id],
                prefix_cost
                    .checked_add(additional)
                    .capacity("block tax exhausted"),
            ) {
                return true;
            }
            candidates.push((id, additional));
        }
        if candidates.len() > GROUP {
            return false;
        }
        let combinations = 1usize << candidates.len();
        legality_work::product(combinations, candidates.len());
        for mask in 1..combinations {
            if mask.count_ones() < 2 {
                continue;
            }
            let mut additional = [0; GROUP];
            let mut count = 0;
            let mut cost = prefix_cost;
            for (index, &(id, extra)) in candidates.iter().enumerate() {
                if mask & (1 << index) != 0 {
                    additional[count] = id;
                    count += 1;
                    cost = cost.checked_add(extra).capacity("block tax exhausted");
                }
            }
            if payable_completion(&additional[..count], cost) {
                return true;
            }
        }
        false
    }

    // Each blocker has already been checked against its target, with no
    // priority between declarations. Count requirements against the actual
    // pairs, even if the optimizer only considered a prefix of the army.
    // Favor the submission on uncertain static checks. An alternative
    // earns points only for requirements proven active.
    fn declaration_block_score(&self, chosen: &[(CardId, CardId)], upper: bool) -> usize {
        let mut counts = legality_work::table(0usize, self.state.objects.len());
        let selections = BlockSelections::from_pairs(chosen);
        let mut seen = linear::IdSet::default();
        let mut score = 0;
        let mut checks = StaticChecks::new(upper);
        legality_work::relation_reads(chosen.len());
        for &(blocker, attacker) in chosen {
            counts[attacker as usize] += 1;
            if seen.insert(blocker) {
                score += self.intrinsic_block_requirements(blocker, false, &mut checks);
            }
        }

        let blocks = |attacker: ObjectRef| {
            if self.object_ref(attacker.card) == attacker {
                counts[attacker.card as usize]
            } else {
                0
            }
        };
        if let Some(rules) = &self.state.combat_rules {
            legality_work::relation_reads(
                rules.must_be_blocked.len()
                    + rules.all_blockers_required.len()
                    + rules.creature_requirements.len(),
            );
            for &attacker in &rules.must_be_blocked {
                score += usize::from(blocks(attacker) != 0);
            }
            for &attacker in &rules.all_blockers_required {
                score += blocks(attacker);
            }
            for row in &rules.creature_requirements {
                if row.require_block
                    && self.object_ref(row.blocker.card) == row.blocker
                    && row.attacker.map_or_else(
                        || selections.used(row.blocker.card) != 0,
                        |required| {
                            self.object_ref(required.card) == required
                                && selections.contains(row.blocker.card, required.card)
                        },
                    )
                {
                    score += 1;
                }
            }
        }
        for (i, &n) in counts.iter().enumerate() {
            if n > 0 {
                let id = i as CardId;
                score += usize::from(self.printed_block_requirement(id, &mut checks));
                score += n * self.intrinsic_block_requirements(id, true, &mut checks);
            }
        }
        for &source in &self.state.static_sources {
            if let Some(recipient) = self.state.objects[source as usize].attached_to
                && blocks(recipient) != 0
                && self.attachment_requires_block(source, recipient, &mut checks)
            {
                score += 1;
            }
        }
        let query = self.characteristic_query();
        let qualified = self.qualified_block_requirements(&mut checks, &query);
        let selected_types = self.selected_block_types(chosen, &qualified, &query);
        for attacker in &self.state.attackers {
            if let Some(&types) = selected_types.get(u128::from(attacker.card)) {
                score += qualified
                    .weights(attacker.card)
                    .iter()
                    .filter(|&&(kind, _)| types.contains_type(kind))
                    .map(|&(_, weight)| weight)
                    .sum::<usize>();
            }
        }
        score
    }

    // The same blocker may cover several attackers. It still cannot be
    // its own company when forbidden to block alone.
    fn lure_assignment_score(&self, pairs: &[(CardId, CardId)]) -> usize {
        let Some(&(first, _)) = pairs.first() else {
            return 0;
        };
        if self.combat_requires_company(first)
            && legality_work::rows(pairs)
                .iter()
                .all(|&(id, _)| id == first)
        {
            return 0;
        }
        self.declaration_block_score(pairs, false)
    }

    fn mixed_lure_score(
        &self,
        groups: &[LureGroup],
        capacities: &[usize],
        mut pairs: Vec<(CardId, CardId)>,
    ) -> usize {
        let mut remaining = legality_work::rows(capacities).to_vec();
        let mut counts = legality_work::table(0usize, capacities.len());
        for &(blocker, attacker) in legality_work::rows(&pairs) {
            if remaining[blocker as usize] == 0 {
                return 0;
            }
            remaining[blocker as usize] -= 1;
            counts[attacker as usize] += 1;
        }
        // Reserve complete groups first, then fill additional slots. A
        // failed minimum (menace, all defenders) consumes no capacity.
        // Each group occurs once per pass, even for unlimited blockers.
        for reserve in [true, false] {
            let selected = BlockSelections::from_pairs(legality_work::rows(&pairs));
            for group in groups {
                let count = &mut counts[group.attacker as usize];
                let limit = if reserve {
                    group.minimum
                } else {
                    group.maximum
                };
                let begin = pairs.len();
                for &(id, attacker) in legality_work::rows(&group.eligible) {
                    if *count + (pairs.len() - begin) >= limit {
                        break;
                    }
                    if remaining[id as usize] != 0 && !selected.contains(id, attacker) {
                        pairs.push((id, attacker));
                    }
                }
                let added = pairs.len() - begin;
                if *count + added < group.minimum {
                    pairs.truncate(begin);
                    continue;
                }
                *count += added;
                for &(id, _) in legality_work::rows(&pairs[begin..]) {
                    remaining[id as usize] -= 1;
                }
            }
        }
        self.lure_assignment_score(&pairs)
    }

    /// Compare a fixed number of lures against the full defense. Prefer
    /// started groups among ties, but keep disjoint evasion alternatives.
    fn best_lure_score(&self, paid: Option<AllowedPaidBlockers<'_>>) -> usize {
        let mut temporary = linear::IdMap::<usize>::default();
        if let Some(rules) = &self.state.combat_rules {
            for &object in legality_work::rows(&rules.all_blockers_required) {
                *temporary.entry(linear::identity(Some(object))) += 1;
            }
        }
        let mut assigned = legality_work::table(0usize, self.state.objects.len());
        for &(_, attacker) in legality_work::rows(&self.state.selected_blocks) {
            assigned[attacker as usize] += 1;
        }
        let mut checks = StaticChecks::new(false);
        let mut retained = legality_work::table(false, assigned.len());
        let mut candidates = Vec::with_capacity(MAX_TARGETS);
        for a in legality_work::rows(&self.state.attackers) {
            let weight = self.intrinsic_block_requirements(a.card, true, &mut checks)
                + temporary
                    .get(linear::identity(Some(self.object_ref(a.card))))
                    .copied()
                    .unwrap_or_default();
            if weight == 0 {
                continue;
            }
            retained[a.card as usize] = true;
            let rank = (weight, assigned[a.card as usize]);
            let position = candidates.partition_point(|&(key, _)| key >= rank);
            if position < MAX_TARGETS {
                if candidates.len() == MAX_TARGETS {
                    candidates.pop();
                }
                candidates.insert(position, (rank, a.card));
            }
        }
        let mut groups: Vec<_> = candidates
            .into_iter()
            .filter_map(|(_, attacker)| {
                let minimum = self.complete_block_minimum(attacker);
                let maximum = if self.attacker_at_most_one_blocker(attacker) {
                    1
                } else {
                    usize::MAX
                };
                (minimum <= maximum).then_some(LureGroup {
                    attacker,
                    minimum,
                    maximum,
                    eligible: Vec::new(),
                })
            })
            .collect();
        if groups.is_empty() {
            return 0;
        }
        let query = self.characteristic_query();
        let mut capacities = legality_work::table(0usize, assigned.len());
        let mut choices = legality_work::table(0usize, assigned.len());
        for (index, object) in legality_work::rows(&self.state.objects).iter().enumerate() {
            let id = index as CardId;
            if object.zone != Zone::Battlefield
                || object.controller == self.state.active
                || object.tapped
                || paid.is_some_and(|allowed| !allowed.permits(id))
                || !self.can_be_blocker_with(id, || query.stats(id))
            {
                continue;
            }
            capacities[index] = self.blocker_capacity(id);
            legality_work::charge(groups.len());
            for group in &mut groups {
                if self.can_block_eligible_pair(id, group.attacker) {
                    group.eligible.push((id, group.attacker));
                    choices[index] += 1;
                }
            }
        }
        let mut best = 0;
        for group in &mut groups {
            // Prefer defenders with fewer alternatives when filling a
            // minimum. A reach blocker may be needed by a flying lure.
            linear::order(&mut group.eligible, |&(id, _)| choices[id as usize] as u128);
            let n = group.maximum.min(group.eligible.len());
            if n >= group.minimum {
                best = best.max(self.lure_assignment_score(&group.eligible[..n]));
            }
        }
        if groups.len() > 1 {
            best = best.max(self.mixed_lure_score(&groups, &capacities, Vec::new()));
            // The submission may already have formed profitable groups.
            // Keep whole groups so their minima remain satisfied and use
            // spare slots or blockers assigned to non-lures elsewhere.
            let kept: Vec<_> = legality_work::rows(&self.state.selected_blocks)
                .iter()
                .copied()
                .filter(|&(_, attacker)| retained[attacker as usize])
                .collect();
            if !kept.is_empty() {
                best = best.max(self.mixed_lure_score(&groups, &capacities, kept));
            }
        }
        best
    }

    /// When a large combat exceeds the weighted table, an additional free
    /// block still witnesses a strictly better declaration. Check only unused
    /// blockers, so a complete prefix cannot hide the next required creature.
    /// Both eligibility checks and pair checks have input-independent bounds.
    fn free_required_block_available(&self, taxes: &combat_restrictions::BlockTaxes) -> bool {
        let chosen = &self.state.selected_blocks;
        let selected = BlockSelections::from_pairs(chosen);
        legality_work::relation_reads(chosen.len());
        let mut started = legality_work::table(false, self.state.objects.len());
        for &(_, attacker) in chosen {
            started[attacker as usize] = true;
        }
        let available: Vec<_> = self
            .free_block_witnesses(&selected, taxes)
            .into_iter()
            .filter(|&id| self.can_be_blocker(id))
            .collect();
        if available.is_empty() {
            return false;
        }
        let every_creature = self.opposing_block_choices(self.state.active.other()) != 0;
        let mut checks = StaticChecks::new(false);
        let mut remaining = MAX_PAIRS;
        for attacker in self.block_target_witnesses(&started) {
            // Without a general requirement to block, only a lure proves
            // that adding any free eligible blocker improves this score.
            if !every_creature
                && self.intrinsic_block_requirements(attacker, true, &mut checks) == 0
                && !self.state.combat_rules.as_ref().is_some_and(|rules| {
                    legality_work::rows(&rules.all_blockers_required)
                        .contains(&self.object_ref(attacker))
                })
            {
                continue;
            }
            let one = self.attacker_at_most_one_blocker(attacker);
            let started = started[attacker as usize];
            let minimum = if started {
                1
            } else {
                self.complete_block_minimum(attacker)
            };
            if one && (started || minimum > 1) {
                continue;
            }
            let mut eligible = 0;
            for &blocker in &available {
                if remaining == 0 {
                    return false;
                }
                remaining -= 1;
                if self.can_block_eligible_pair(blocker, attacker) {
                    eligible += 1;
                    if eligible >= minimum
                        && (!chosen.is_empty()
                            || eligible > 1 && !one
                            || !self.combat_requires_company(blocker))
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub(in crate::engine) fn block_requirements_complete(
        &self,
        taxes: &combat_restrictions::BlockTaxes,
    ) -> bool {
        if !self.any_block_requirement() {
            return true;
        }
        if taxes.uniform != 0 && self.state.selected_blocks.is_empty() {
            return true;
        }
        let paid = taxes
            .any()
            .then(|| BlockSelections::from_pairs(&self.state.selected_blocks));
        let allowed = paid.as_ref().map(|selected| AllowedPaidBlockers {
            taxes,
            selected,
            additional: &[],
        });
        let maximum = self.block_score(&[], allowed);
        let known = maximum.possible.unwrap_or(0);
        let submitted = std::cell::LazyCell::new(|| {
            self.declaration_block_score(&self.state.selected_blocks, true)
        });
        if known != 0 && *submitted < known {
            return false;
        }
        maximum.complete || {
            let lure = self.best_lure_score(allowed);
            (lure == 0 || *submitted >= lure) && !self.free_required_block_available(taxes)
        }
    }
}
