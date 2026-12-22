//! Block requirements use a bounded table of progress counters. A row is
//! always a complete assignment of the blockers processed so far. No walk
//! over assignments, combinations of menace attackers, or residual graph.
use super::*;

// The pair predicate can itself read the whole board. Bound *calls* to it,
// including the case in which every candidate fails. A larger declaration
// remains the player's choice. Never reject a prefix using a partial maximum.
const MAX_BLOCKERS: usize = 64;
const MAX_PAIRS: usize = 192;
const MAX_TARGETS: usize = 8;
const MAX_ROWS: usize = 256;

struct TargetProgress {
    card: CardId,
    minimum: usize,
    one: bool,
    weight: usize,
    stride: usize,
}

impl TargetProgress {
    fn count(&self, row: usize) -> usize {
        row / self.stride % (self.minimum + 1)
    }
    fn advance(&self, row: usize) -> Option<(usize, usize)> {
        let count = self.count(row);
        if self.one && count != 0 {
            return None;
        }
        let next = if count < self.minimum {
            row + self.stride
        } else {
            row
        };
        Some((next, if count == 0 { self.weight } else { 0 }))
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

fn add_block(from: Company, to: &mut Company, needs_company: bool, score: usize) {
    for (i, current) in from.into_iter().enumerate() {
        if let Some(current) = current {
            let index = if i == 0 {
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
    fn any_block_requirement(&self) -> bool {
        self.state.combat_rules.as_ref().is_some_and(|rules| {
            !rules.must_be_blocked.is_empty()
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
                    .static_ability_groups()
                    .iter()
                    .any(|group| {
                        group.fragments.iter().any(|fragment| {
                            matches!(
                                fragment,
                                StaticAbilityFragment::MustBeBlocked
                                    | StaticAbilityFragment::AttachedAttackerMustBeBlocked
                                    | StaticAbilityFragment::BlocksEachCombat
                                    | StaticAbilityFragment::MustBeBlockedByAll
                            )
                        })
                    })
            })
    }

    fn intrinsic_block_requirements(&self, id: CardId, attacking: bool) -> usize {
        use crate::cards::StaticAbilityFragment;
        let object = &self.state.objects[id as usize];
        if object.zone != Zone::Battlefield {
            return 0;
        }
        let query = std::cell::OnceCell::new();
        object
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
                }) && query
                    .get_or_init(|| self.characteristic_query())
                    .continuous_group_available(self.object_ref(id), *index, group)
            })
            .count()
    }

    pub(super) fn creature_block_requirement_weight(
        &self,
        blocker: CardId,
        attacker: CardId,
    ) -> usize {
        self.intrinsic_block_requirements(blocker, false)
            + self.intrinsic_block_requirements(attacker, true)
            + self.state.combat_rules.as_ref().map_or(0, |rules| {
                let blocker = self.object_ref(blocker);
                let attacker = self.object_ref(attacker);
                rules
                    .creature_requirements
                    .iter()
                    .filter(|row| {
                        row.blocker == blocker
                            && row.attacker.is_none_or(|required| required == attacker)
                    })
                    .count()
                    + rules
                        .all_blockers_required
                        .iter()
                        .filter(|&&row| row == attacker)
                        .count()
            })
    }

    fn block_score(&self, selected: &[(CardId, CardId)]) -> Score {
        let mut taken = legality_work::table(false, self.state.objects.len());
        let mut counts = legality_work::table(0usize, self.state.objects.len());
        if selected.len() > MAX_BLOCKERS {
            return Score {
                possible: None,
                complete: false,
            };
        }
        let mut score = 0;
        for &(blocker, attacker) in selected {
            taken[blocker as usize] = true;
            let n = &mut counts[attacker as usize];
            if *n == 0 {
                score += self.block_requirement_weight(attacker);
            }
            *n += 1;
            score += self.creature_block_requirement_weight(blocker, attacker);
        }
        let mut complete = true;
        let mut blockers = Vec::new();
        let mut inspected = 0;
        for (i, o) in self.state.objects.iter().enumerate() {
            if taken[i]
                || o.zone != Zone::Battlefield
                || o.tapped
                || o.controller == self.state.active
            {
                continue;
            }
            if inspected == MAX_BLOCKERS {
                complete = false;
                break;
            }
            inspected += 1;
            if self.can_be_blocker(i as CardId) {
                blockers.push(i as CardId);
            }
        }
        let limit = MAX_TARGETS.min(MAX_PAIRS / blockers.len().max(1));
        let mut targets = Vec::new();
        let mut rows = 1;
        let mut start = 0;
        // Keep started bundles first so every witness completes its prefix.
        let mut visited = 0;
        for started in [true, false] {
            for a in &self.state.attackers {
                let n = counts[a.card as usize];
                if (n != 0) != started {
                    continue;
                }
                if visited >= limit {
                    complete = false;
                    if started {
                        return Score {
                            possible: None,
                            complete,
                        };
                    }
                    break;
                }
                visited += 1;
                let minimum = self.minimum_blockers(a.card);
                let one = self.attacker_at_most_one_blocker(a.card);
                if one && (minimum > 1 || n > 1) {
                    if n > 0 {
                        return Score {
                            possible: None,
                            complete: true,
                        };
                    }
                    continue;
                }
                let new_rows = rows * (minimum + 1);
                if new_rows > MAX_ROWS {
                    complete = false;
                    if started {
                        return Score {
                            possible: None,
                            complete,
                        };
                    }
                    break;
                }
                targets.push(TargetProgress {
                    card: a.card,
                    minimum,
                    one,
                    weight: self.block_requirement_weight(a.card),
                    stride: rows,
                });
                start += n.min(minimum) * rows;
                rows = new_rows;
            }
        }
        let company = match selected {
            [] => 0,
            [(b, _)] => 1 + usize::from(self.combat_requires_company(*b)),
            _ => 3,
        };
        let mut current = legality_work::table([None; 4], rows);
        let mut next = current.clone();
        current[start][company] = Some(score);
        for blocker in blockers {
            let company = self.combat_requires_company(blocker);
            next.copy_from_slice(&current); // Declining to block.
            for target in &targets {
                if !self.can_block_pair(blocker, target.card) {
                    continue;
                }
                let pair = self.creature_block_requirement_weight(blocker, target.card);
                for (row, &from) in current.iter().enumerate() {
                    if let Some((to, first)) = target.advance(row) {
                        add_block(from, &mut next[to], company, pair + first);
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
        Score { possible, complete }
    }

    #[cfg(feature = "test-support")]
    pub(super) fn maximum_weighted_block_requirements(
        &self,
        selected: &[(CardId, CardId)],
    ) -> Option<usize> {
        self.block_score(selected).possible
    }

    pub(in crate::engine) fn block_requirements_preserved(
        &self,
        blocker: CardId,
        attacker: CardId,
    ) -> bool {
        if !self.any_block_requirement() {
            return true;
        }
        let global = self.block_score(&[]);
        if !global.complete {
            return true;
        }
        let mut selected = self.state.selected_blocks.clone();
        selected.push((blocker, attacker));
        let extension = self.block_score(&selected);
        !extension.complete || extension.possible == global.possible
    }

    pub(in crate::engine) fn block_requirements_complete(&self) -> bool {
        if !self.any_block_requirement() {
            return true;
        }
        let best = self.block_score(&[]);
        if best.possible == Some(0) {
            return true;
        }
        let chosen = &self.state.selected_blocks;
        if chosen.len() > MAX_BLOCKERS {
            return true;
        }
        let mut counted = legality_work::table(false, self.state.objects.len());
        let mut attained = 0;
        for &(b, a) in chosen {
            if !std::mem::replace(&mut counted[a as usize], true) {
                attained += self.block_requirement_weight(a);
            }
            attained += self.creature_block_requirement_weight(b, a);
        }
        // If there are more interacting requirements than we can certify,
        // the player declares the assignment. Still reject any declaration
        // strictly dominated by a concrete alternative already found.
        best.possible.is_none_or(|known| attained >= known)
    }
}
