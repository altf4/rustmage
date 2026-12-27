//! Continuous designations are acquired from a complete characteristic world,
//! before trigger matching or state-based actions. Each world owns its bits.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::StaticAbilityFragment;
use std::cell::LazyCell;

pub(super) const CITYS_BLESSING_THRESHOLD: usize = 10;

#[derive(Default)]
pub(super) struct Acquisitions {
    pub(super) enduring_story: [bool; 2],
    pub(super) citys_blessing: [bool; 2],
}

#[cfg(feature = "test-support")]
thread_local! {
    static BLESSING_COUNT_WORK: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
    static PROJECTED_BLESSING_COUNT_WORK: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
}

fn blessing_thresholds<W: CharacteristicWorld + ?Sized>(
    world: &W,
    players: [bool; 2],
) -> [bool; 2] {
    if players == [false; 2] {
        return players;
    }

    let mut reached = [false; 2];
    let mut counts = [0; 2];
    let mut visited = 0;
    for (index, _) in world.game().state.objects.iter().enumerate() {
        visited = index + 1;
        let object = world.object(index as CardId);
        let seat = object.controller.index();
        if object.zone == Zone::Battlefield && players[seat] && !reached[seat] {
            counts[seat] += 1;
            reached[seat] = counts[seat] == CITYS_BLESSING_THRESHOLD;
            if reached == players {
                break;
            }
        }
    }
    legality_work::charge(visited);
    #[cfg(feature = "test-support")]
    {
        let meter = if matches!(
            world.layer_owner(),
            Some(ability_evaluation::LayerOwner::Funding(_))
        ) {
            &PROJECTED_BLESSING_COUNT_WORK
        } else {
            &BLESSING_COUNT_WORK
        };
        let (walks, rows) = meter.get();
        meter.set((walks + 1, rows + visited));
    }
    reached
}

/// Find each controller's live providers once, then count the qualifying board
/// for each designation. Unrelated boards never construct a layered query.
pub(super) fn acquisitions<W: CharacteristicWorld + ?Sized>(
    world: &W,
    blessing_thresholds: impl FnOnce([bool; 2]) -> [bool; 2],
) -> Acquisitions {
    let players = [Player::P0, Player::P1];
    let needs_story = players.map(|player| !world.has_enduring_story(player));
    let needs_blessing = players.map(|player| !world.has_citys_blessing(player));
    let mut found = Acquisitions::default();
    if needs_story == [false; 2] && needs_blessing == [false; 2] {
        return found;
    }

    let query = LazyCell::new(|| characteristic_query::CharacteristicQuery::in_world(world));
    for &id in world.static_sources() {
        let object = world.object(id);
        let seat = object.controller.index();
        if object.zone != Zone::Battlefield
            || ((!needs_story[seat] || found.enduring_story[seat])
                && (!needs_blessing[seat] || found.citys_blessing[seat]))
        {
            continue;
        }
        for fragment in object
            .card
            .static_ability_groups()
            .iter()
            .flat_map(|group| group.fragments)
        {
            match fragment {
                StaticAbilityFragment::Storied
                    if needs_story[seat]
                        && !found.enduring_story[seat]
                        && query.continuous_fragment_available(id, |candidate| {
                            matches!(candidate, StaticAbilityFragment::Storied)
                        }) =>
                {
                    found.enduring_story[seat] = true;
                }
                StaticAbilityFragment::Ascend
                    if needs_blessing[seat]
                        && !found.citys_blessing[seat]
                        && query.continuous_fragment_available(id, |candidate| {
                            matches!(candidate, StaticAbilityFragment::Ascend)
                        }) =>
                {
                    found.citys_blessing[seat] = true;
                }
                _ => {}
            }
        }
        if found.enduring_story == needs_story && found.citys_blessing == needs_blessing {
            break;
        }
    }

    found.enduring_story = std::array::from_fn(|seat| {
        found.enduring_story[seat]
            && world
                .game()
                .state
                .objects
                .iter()
                .enumerate()
                .filter(|(id, _)| {
                    let id = *id as CardId;
                    let object = world.object(id);
                    object.zone == Zone::Battlefield
                        && object.controller == players[seat]
                        && (query.kinds(id) & 16 != 0
                            || query.legendary(id)
                            || query.subtypes(id).has(object.card, "Saga"))
                })
                .take(3)
                .count()
                == 3
    });
    found.citys_blessing = blessing_thresholds(found.citys_blessing);
    found
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn refresh_continuous_designations(&mut self) {
        let acquired = acquisitions(self, |players| blessing_thresholds(self, players));
        for (seat, player) in self.state.players.iter_mut().enumerate() {
            player.enduring_story |= acquired.enduring_story[seat];
            player.citys_blessing |= acquired.citys_blessing[seat];
        }
    }

    pub(super) fn ascend_spell(&mut self, player: Player) {
        if !self.state.players[player.index()].citys_blessing
            && blessing_thresholds(self, [player == Player::P0, player == Player::P1])
                [player.index()]
        {
            self.state.players[player.index()].citys_blessing = true;
        }
    }

    #[cfg(feature = "test-support")]
    pub fn take_blessing_count_work() -> (usize, usize) {
        BLESSING_COUNT_WORK.replace((0, 0))
    }

    #[cfg(feature = "test-support")]
    pub fn take_projected_blessing_count_work() -> (usize, usize) {
        PROJECTED_BLESSING_COUNT_WORK.replace((0, 0))
    }
}
