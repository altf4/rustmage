//! Owned sequential proliferate choices and their simultaneous counter event.
use super::*;
use crate::cards::PlayerCounterKind;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ProliferateGroup {
    pub count: u128,
    pub used: legality_work::Rows<(ObjectRef, u16)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ProliferateSequence {
    pub player: Player,
    pub remaining: u128,
    /// Compact equivalent siblings retain exactly the replacement effects already applied.
    pub pending: std::collections::VecDeque<ProliferateGroup>,
    pub ready: bool,
    pub permanents: legality_work::Rows<ObjectRef>,
    pub players: u8,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct ProliferateView {
    pub player: Player,
    pub remaining: u128,
    pub selected_permanents: Vec<ObjectRef>,
    pub selected_players: Vec<Player>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ProliferateSequence {
    pub(super) fn view(&self) -> ProliferateView {
        ProliferateView {
            player: self.player,
            remaining: self.pending.iter().fold(
                self.remaining
                    .checked_add(u128::from(self.ready))
                    .capacity("proliferate quantity exhausted"),
                |total, group| {
                    total
                        .checked_add(group.count)
                        .capacity("proliferate quantity exhausted")
                },
            ),
            selected_permanents: self.permanents.to_vec(),
            selected_players: [Player::P0, Player::P1]
                .into_iter()
                .filter(|p| self.players & (1 << p.index()) != 0)
                .collect(),
        }
    }
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.permanents.len() * std::mem::size_of::<ObjectRef>()
            + self
                .pending
                .iter()
                .map(|group| {
                    std::mem::size_of::<ProliferateGroup>()
                        + group.used.len() * std::mem::size_of::<(ObjectRef, u16)>()
                })
                .sum::<usize>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn proliferated_event(&mut self, player: Player) {
        let ids: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let observes = object.zone == Zone::Battlefield
                    || (object.zone == Zone::Graveyard
                        && object.card.triggers().iter().any(|ability| {
                            ability.condition.origin() == Some(TargetZone::Graveyard)
                                && matches!(
                                    ability.condition.event(),
                                    TriggerCondition::Proliferated(_)
                                )
                        }));
                observes.then_some(id as CardId)
            })
            .collect();
        let sources = self.indexed_trigger_sources(&ids);
        for (source, grant) in sources {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if let TriggerCondition::Proliferated(relation) = ability.condition.event() {
                    let matches = match relation {
                        CastRelation::You => source.controller == player,
                        CastRelation::Opponent => source.controller != player,
                        CastRelation::Any => true,
                    };
                    if matches {
                        self.queue_trigger_from(&source, index, grant.map(Box::new));
                    }
                }
            }
        }
    }
    pub(super) fn start_proliferate(&mut self, player: Player, remaining: u128) {
        if remaining != 0 {
            self.state.active_resolution_mut().proliferate = Some(Box::new(ProliferateSequence {
                player,
                remaining,
                pending: std::collections::VecDeque::new(),
                ready: false,
                permanents: Default::default(),
                players: 0,
            }));
        }
    }
    pub(super) fn advance_proliferate(&mut self) -> bool {
        loop {
            let Some(sequence) = self.state.active_resolution_mut().proliferate.as_mut() else {
                return false;
            };
            if sequence.ready {
                self.state.pending = Pending::Proliferate {
                    player: sequence.player,
                };
                return true;
            }
            let player = sequence.player;
            let used = if let Some(group) = sequence.pending.front_mut() {
                let used = group.used.clone();
                group.count -= 1;
                if group.count == 0 {
                    sequence.pending.pop_front();
                }
                used
            } else if sequence.remaining > 0 {
                sequence.remaining -= 1;
                Default::default()
            } else {
                self.state.active_resolution_mut().proliferate = None;
                return false;
            };
            // Each derived event retains its own applied-effect identities. Resolve
            // this event and its choice before inspecting its next sibling.
            self.stage_proliferate_replacements(player, used.into());
            if self.advance_replacements(false) {
                return true;
            }
        }
    }
    fn one_of_each_permanent_counter_kind(
        &self,
        object: ObjectRef,
    ) -> Option<(ObjectRef, Counters)> {
        if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
            return None;
        }
        let current = self.counter_amounts(object.card);
        let mut added = Counters::from(InitialCounters {
            lore: u64::from(current.hot.lore > 0),
            plus_one: u64::from(current.hot.plus_one > 0),
            minus_one: u64::from(current.hot.minus_one > 0),
            stun: u64::from(current.hot.stun > 0),
            loyalty: u64::from(current.hot.loyalty > 0),
        });
        for &(kind, _) in current.named.into_iter().flat_map(|named| named.entries()) {
            added.add(kind, 1);
        }
        added.has_any().then_some((object, added))
    }

    fn one_of_each_player_counter_kind(&self, player: Player) -> [u64; 5] {
        let mut added = [0; 5];
        for kind in PlayerCounterKind::ALL {
            added[kind.index()] =
                u64::from(self.state.players[player.index()].player_counter(kind) > 0);
        }
        added
    }

    pub(super) fn add_one_counter_of_each_kind_to_target(&mut self, item: &SpellView) {
        let group = self.state.active_resolution().target_group;
        let Some(target) = item.targets.iter().find(|target| target.group == group) else {
            return;
        };
        let mut players = [[0; 5]; 2];
        let changes = match (target.target, target.object) {
            (Target::Player(player), None) => {
                players[player.index()] = self.one_of_each_player_counter_kind(player);
                Vec::new()
            }
            (Target::Card(_), Some(object)) => self
                .one_of_each_permanent_counter_kind(object)
                .into_iter()
                .collect::<Vec<_>>(),
            _ => return,
        };
        if !changes.is_empty() || players.iter().flatten().any(|&amount| amount != 0) {
            self.effect_counters_with_players(
                changes,
                players,
                item.controller,
                replacements::ResumeMode::Program,
            );
        }
    }

    pub(super) fn finish_proliferate(&mut self) {
        let mut sequence = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .proliferate
            .take()
            .or_rollback("proliferate");
        let mut counters = [[0; 5]; 2];
        for player in [Player::P0, Player::P1] {
            if sequence.players & (1 << player.index()) != 0 {
                counters[player.index()] = self.one_of_each_player_counter_kind(player);
            }
        }
        let changes = sequence
            .permanents
            .drain(..)
            .filter_map(|object| self.one_of_each_permanent_counter_kind(object))
            .collect();
        sequence.ready = false;
        sequence.players = 0;
        let player = sequence.player;
        if sequence.remaining != 0 || !sequence.pending.is_empty() {
            self.state.active_resolution_mut().proliferate = Some(sequence);
        }
        self.state.pending = Pending::Priority;
        self.proliferate_counters(changes, counters, player);
    }
}
