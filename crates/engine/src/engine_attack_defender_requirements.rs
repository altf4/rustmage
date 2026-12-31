//! Weighted combat assignment for requirements naming an exact planeswalker.
use super::*;

pub(super) struct SpecificAttackMatching {
    // Low bit records a player/planeswalker attack. The high bits count
    // attackers, capped at two because company restrictions need a partner.
    scores: Vec<[Option<usize>; 6]>,
    single: Option<usize>,
    company: bool,
    against_player_or_walker: usize,
}

impl SpecificAttackMatching {
    pub(super) fn new(
        slots: usize,
        fixed: &[Attacker],
        score: usize,
        company: bool,
        has_company: bool,
        against_player_or_walker: usize,
    ) -> Self {
        let qualifies = Game::attacks_player_or_planeswalker(fixed);
        let mut scores = legality_work::table([None; 6], 1 << slots);
        scores[0][fixed.len().min(2) * 2 + usize::from(qualifies)] = Some(score);
        let single = if has_company && fixed.len() <= 1 {
            Some(score + against_player_or_walker * usize::from(qualifies))
        } else {
            None
        };
        Self {
            scores,
            single,
            company,
            against_player_or_walker,
        }
    }

    pub(super) fn consider(
        &mut self,
        attack_alone: bool,
        battle: Option<usize>,
        player_or_walker: Option<usize>,
        limited: &[Option<usize>],
    ) {
        if attack_alone {
            self.single = self
                .single
                .max(battle)
                .max(player_or_walker.map(|score| score + self.against_player_or_walker))
                .max(
                    limited
                        .iter()
                        .flatten()
                        .max()
                        .map(|score| score + self.against_player_or_walker),
                );
        }
        for mask in (0..self.scores.len()).rev() {
            // Snapshot this row, so an unrestricted route cannot reuse the
            // same attacker even though it writes to the current mask.
            for (state, score) in self.scores[mask].into_iter().enumerate() {
                let Some(score) = score else { continue };
                let next = ((state / 2 + 1).min(2) * 2) | (state & 1);
                if let Some(weight) = battle {
                    self.scores[mask][next] = self.scores[mask][next].max(Some(score + weight));
                }
                if let Some(weight) = player_or_walker {
                    self.scores[mask][next | 1] =
                        self.scores[mask][next | 1].max(Some(score + weight));
                }
                for (slot, &weight) in limited.iter().enumerate() {
                    if let Some(weight) = weight
                        && mask & (1 << slot) == 0
                    {
                        let occupied = mask | (1 << slot);
                        self.scores[occupied][next | 1] =
                            self.scores[occupied][next | 1].max(Some(score + weight));
                    }
                }
            }
        }
    }

    pub(super) fn best(self) -> Option<usize> {
        let bonus = self.against_player_or_walker;
        let minimum_state = if self.company { 4 } else { 0 };
        self.scores
            .into_iter()
            .flat_map(|scores| {
                scores
                    .into_iter()
                    .enumerate()
                    .skip(minimum_state)
                    .filter_map(move |(state, score)| score.map(|s| s + bonus * (state & 1)))
            })
            .max()
            .max(self.single)
    }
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

    // Above the normal assignment bound, look for an improvement that uses
    // an unoccupied exact route and leaves all other selections fixed.
    pub(super) fn can_improve_exact_attack(
        &self,
        actor: Player,
        card: CardId,
        selected: Option<CombatDefender>,
    ) -> bool {
        let attacker = self.object_ref(card);
        let player = CombatDefender::Player(actor.other());
        let (player_tax, walker_tax) = self.attack_controller_taxes(actor.other());
        let player_score =
            self.player_attack_preference(actor) + self.player_attack_requirement_count(card);
        let selected_score = match selected {
            Some(CombatDefender::Planeswalker(walker)) => {
                self.specific_defender_attack_score(card, walker)
            }
            Some(CombatDefender::Player(_)) => player_score,
            _ => 0,
        };
        if selected.is_some()
            && selected != Some(player)
            && player_tax == 0
            && self.can_attack_defender(card, player)
            && player_score > selected_score
        {
            return true;
        }
        walker_tax == 0
            && self.active_planeswalker_attack_requirements().any(|row| {
                let walker = row.defender;
                let route = CombatDefender::Planeswalker(walker);
                row.attacker == attacker
                    && selected != Some(route)
                    && self.on_battlefield(walker.card)
                    && self.object_ref(walker.card) == walker
                    && self.state.objects[walker.card as usize].controller == actor.other()
                    && self.current_kinds(walker.card) & 64 != 0
                    && self.attack_slot_free(walker, Some(card))
                    && self.can_attack_defender(card, route)
                    && self.specific_defender_attack_score(card, walker) > selected_score
            })
    }
}
