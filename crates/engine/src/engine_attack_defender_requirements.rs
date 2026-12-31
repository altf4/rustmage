//! Weighted combat assignment for requirements naming an exact planeswalker.
use super::*;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

#[derive(Clone, Copy)]
struct Route {
    to: usize,
    reverse: usize,
    capacity: usize,
    cost: i128,
}

struct AttackAssignments {
    edges: Vec<Vec<Route>>,
    potential: Vec<i128>,
}

impl AttackAssignments {
    fn new(nodes: usize) -> Self {
        Self {
            edges: legality_work::table(Vec::new(), nodes),
            potential: legality_work::table(0, nodes),
        }
    }

    fn add(&mut self, from: usize, to: usize, capacity: usize, score: usize) {
        let outgoing = self.edges[from].len();
        let incoming = self.edges[to].len();
        self.edges[from].push(Route {
            to,
            reverse: incoming,
            capacity,
            cost: -(score as i128),
        });
        self.edges[to].push(Route {
            to: from,
            reverse: outgoing,
            capacity: 0,
            cost: score as i128,
        });
    }

    fn initialize_distances(&mut self) {
        // All initially usable edges point forward through the route graph.
        // One topological pass handles their negative costs before Dijkstra.
        for (from, routes) in self.edges.iter().enumerate() {
            legality_work::relation_reads(routes.len());
            for route in routes.iter().filter(|route| route.capacity != 0) {
                self.potential[route.to] =
                    self.potential[route.to].min(self.potential[from] + route.cost);
            }
        }
    }

    fn augment(&mut self, destination: usize) -> Option<i128> {
        let mut distances = legality_work::table(i128::MAX, self.edges.len());
        let mut previous = legality_work::table(None, self.edges.len());
        distances[0] = 0;
        let mut queue = BinaryHeap::from([Reverse((0, 0))]);
        while let Some(Reverse((distance, from))) = queue.pop() {
            if distance != distances[from] {
                continue;
            }
            legality_work::relation_reads(self.edges[from].len());
            for (index, route) in self.edges[from].iter().enumerate() {
                if route.capacity == 0 {
                    continue;
                }
                let reduced = route.cost + self.potential[from] - self.potential[route.to];
                debug_assert!(reduced >= 0);
                let next = distance + reduced;
                if next < distances[route.to] {
                    distances[route.to] = next;
                    previous[route.to] = Some((from, index));
                    queue.push(Reverse((next, route.to)));
                }
            }
        }
        if distances[destination] == i128::MAX {
            return None;
        }
        let delta = distances[destination] + self.potential[destination] - self.potential[0];
        for (potential, distance) in self.potential.iter_mut().zip(distances) {
            if distance != i128::MAX {
                *potential += distance;
            }
        }
        let mut to = destination;
        while let Some((from, index)) = previous[to] {
            let reverse = self.edges[from][index].reverse;
            self.edges[from][index].capacity -= 1;
            self.edges[to][reverse].capacity += 1;
            to = from;
        }
        Some(-delta)
    }
}

pub(super) struct SpecificAttackRoutes {
    pub battle: Option<usize>,
    pub independent: Option<usize>,
    pub shared: Vec<(ObjectRef, usize)>,
    pub alone: bool,
}

pub(super) fn maximum_specific_attack_matching(
    attackers: Vec<SpecificAttackRoutes>,
    fixed_count: usize,
    fixed_score: usize,
    minimum_count: usize,
    fixed_can_finish: bool,
    qualifying_bonus: usize,
) -> Option<usize> {
    let mut slots = BTreeMap::new();
    let mut best = fixed_can_finish.then_some(fixed_score);
    for attacker in &attackers {
        for &(walker, _) in &attacker.shared {
            let slot = slots.len();
            slots.entry(walker).or_insert(slot);
        }
        if attacker.alone {
            best = best
                .max(attacker.battle)
                .max(attacker.independent.map(|score| score + qualifying_bonus))
                .max(
                    attacker
                        .shared
                        .iter()
                        .map(|&(_, score)| score + qualifying_bonus)
                        .max(),
                );
        }
    }
    let first_slot = 1 + attackers.len();
    let qualifying = first_slot + slots.len();
    let destination = qualifying + 1;
    let mut assignments = AttackAssignments::new(destination + 1);
    for (index, attacker) in attackers.into_iter().enumerate() {
        let node = index + 1;
        assignments.add(0, node, 1, 0);
        if let Some(score) = attacker.battle {
            assignments.add(node, destination, 1, score);
        }
        if let Some(score) = attacker.independent {
            assignments.add(node, qualifying, 1, score);
        }
        for (walker, score) in attacker.shared {
            assignments.add(node, first_slot + slots[&walker], 1, score);
        }
    }
    for slot in first_slot..qualifying {
        assignments.add(slot, qualifying, 1, 0);
    }
    // All player and planeswalker routes share one extra score for the
    // first qualifying attack, independent of their per-attacker scores.
    if qualifying_bonus != 0 {
        assignments.add(qualifying, destination, 1, qualifying_bonus);
    }
    assignments.add(qualifying, destination, first_slot - 1, 0);
    assignments.initialize_distances();
    let mut score = fixed_score as i128;
    let mut count = fixed_count;
    while let Some(delta) = assignments.augment(destination) {
        score += delta;
        count += 1;
        if count >= minimum_count {
            let score = usize::try_from(score).capacity("attack requirement score exhausted");
            best = best.max(Some(score));
            // Successive augmentations have nonincreasing score gains.
            // Once company is satisfied, later nonpositive gains cannot win.
            if delta <= 0 {
                break;
            }
        }
    }
    best
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn active_planeswalker_attack_requirements(
        &self,
    ) -> impl Iterator<Item = PlaneswalkerAttackRequirementView> + '_ {
        self.state
            .combat_rules
            .iter()
            .flat_map(|rules| &rules.planeswalker_attack_requirements)
            .copied()
            .filter(|row| {
                row.first_declaration_reached && row.next_controller_turn == Some(self.state.turn)
            })
    }

    pub(super) fn specific_defender_attack_score(
        &self,
        card: CardId,
        defender: ObjectRef,
    ) -> usize {
        let attacker = self.object_ref(card);
        self.active_planeswalker_attack_requirements()
            .filter(|row| row.attacker == attacker && row.defender == defender)
            .count()
    }
}
