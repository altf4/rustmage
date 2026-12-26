//! Individual successful draw events and globally tracked per-turn ordinals.
use super::*;
use crate::cards::StaticAbilityFragment;
use ability_world::CharacteristicWorld;
use std::borrow::Cow;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DrawTriggerView {
    pub player: Player,
    pub ordinal: u64,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn draw_for_turn(&mut self) {
        use crate::cards::StaticAbilityFragment::DrawDuringOtherDrawSteps;
        let active = self.state.active;
        let opponent = active.other();
        let additional = self
            .state
            .static_sources
            .iter()
            .map(|&id| {
                let obj = &self.state.objects[id as usize];
                if obj.controller != opponent
                    || !(obj.zone == Zone::Battlefield
                        || obj.zone == Zone::Command && obj.card.is_emblem())
                {
                    return 0;
                }
                obj.card
                    .static_ability_groups()
                    .iter()
                    .enumerate()
                    .filter(|(index, group)| {
                        group
                            .fragments
                            .iter()
                            .any(|f| matches!(f, DrawDuringOtherDrawSteps))
                            && (obj.zone == Zone::Command
                                || self.characteristic_query().continuous_group_available(
                                    self.object_ref(id),
                                    *index,
                                    group,
                                ))
                    })
                    .count()
            })
            .sum::<usize>();
        // Each ability contributes its own draw event. The draw queue preserves
        // APNAP order across replacements and private miracle decisions.
        self.draw(active);
        for _ in 0..additional {
            self.draw(opponent);
        }
    }

    pub(super) fn quantum_draw_sources(&self, player: Player) -> Vec<ObjectRef> {
        if self.hand_count(player) > 1 {
            return Vec::new();
        }
        self.state
            .static_sources
            .iter()
            .copied()
            .filter(|&id| {
                self.on_battlefield(id)
                    && self.state.objects[id as usize].controller == player
                    && self.state.objects[id as usize].card.static_ability_groups().iter().any(|group| group.fragments.iter().any(|fragment| matches!(fragment, crate::cards::StaticAbilityFragment::AdditionalDrawWithAtMostOneCard)))
                    && self.continuous_fragment_available(id, |fragment| {
                        matches!(fragment, crate::cards::StaticAbilityFragment::AdditionalDrawWithAtMostOneCard)
                    })
            })
            .map(|id| self.object_ref(id))
            .collect()
    }
    pub(super) fn doubled_draw_sources(
        &self,
        player: Player,
    ) -> impl Iterator<Item = ObjectRef> + '_ {
        let exempt = self.state.step == Step::Draw
            && self.state.active == player
            && !self.state.players[player.index()].drew_in_own_draw_step;
        let world = self.characteristic_query();
        ability_world::CharacteristicWorld::static_source_candidates(&world)
            .into_iter()
            .filter(move |&id| {
                self.on_battlefield(id) && self.state.objects[id as usize].controller == player && {
                    let definition =
                        ability_world::CharacteristicWorld::recipe(&world, id).definition;
                    let matches = |fragment: &crate::cards::StaticAbilityFragment| match *fragment {
                        crate::cards::StaticAbilityFragment::DoubleDraw => true,
                        crate::cards::StaticAbilityFragment::DoubleDrawExceptFirst => !exempt,
                        crate::cards::StaticAbilityFragment::ConditionalDoubleDraw(condition) => {
                            self.stat_value(condition, self.object_ref(id), player) != 0
                        }
                        _ => false,
                    };
                    if definition != self.state.objects[id as usize].card {
                        ability_world::CharacteristicWorld::printed_abilities_available(&world, id)
                            && definition
                                .static_ability_groups()
                                .iter()
                                .any(|group| group.fragments.iter().any(matches))
                    } else {
                        self.active_rule_fragment(id, matches)
                    }
                }
            })
            .map(|id| self.object_ref(id))
    }
    pub(super) fn replaced_draw_count_excluding(
        &self,
        player: Player,
        excluded: &[ObjectRef],
    ) -> u128 {
        self.doubled_draw_sources(player)
            .filter(|source| !excluded.contains(source))
            .fold(1u128, |count, _| {
                count
                    .checked_mul(2)
                    .capacity("draw replacement quantity exhausted")
            })
    }

    pub(super) fn draw_rule_sources(&self) -> Cow<'_, [CardId]> {
        if self.state.copy_recipes.is_some() {
            Cow::Owned(self.static_source_candidates())
        } else {
            Cow::Borrowed(self.state.static_sources.as_slice())
        }
    }

    fn active_draw_rule(
        &self,
        id: CardId,
        matches: impl Fn(&StaticAbilityFragment) -> bool,
    ) -> bool {
        self.on_battlefield(id)
            && self
                .recipe(id)
                .definition
                .static_ability_groups()
                .iter()
                .any(|group| group.fragments.iter().any(&matches))
            && self.continuous_fragment_available(id, matches)
    }

    pub(super) fn draws_prohibited(&self, player: Player) -> bool {
        self.draw_amount_prohibited(player, 1)
    }

    pub(super) fn draw_amount_prohibited(&self, player: Player, amount: u128) -> bool {
        if amount == 0 {
            return false;
        }
        let completed = self.state.players[player.index()].cards_drawn_this_turn;
        self.draw_rule_sources().iter().copied().any(|id| {
            let opponent = self.state.objects[id as usize].controller != player;
            self.active_draw_rule(id, |fragment| match *fragment {
                StaticAbilityFragment::CantDrawCards => true,
                StaticAbilityFragment::OpponentDrawLimit(limit) => {
                    opponent && amount > u128::from(limit.saturating_sub(completed))
                }
                _ => false,
            })
        })
    }

    pub(super) fn empty_draw_win_sources(&self, player: Player) -> Vec<ObjectRef> {
        if self.top_library_card(player).is_some() {
            return Vec::new();
        }
        self.draw_rule_sources()
            .iter()
            .copied()
            .filter(|&id| {
                self.state.objects[id as usize].controller == player
                    && self.active_draw_rule(id, |fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::WinInsteadOfEmptyLibraryDraw
                        )
                    })
            })
            .map(|id| self.object_ref(id))
            .collect()
    }

    pub(super) fn skips_empty_library_draws(&self, player: Player) -> bool {
        self.skip_empty_draw_sources(player).next().is_some()
    }
    pub(super) fn skip_empty_draw_sources(
        &self,
        player: Player,
    ) -> impl Iterator<Item = ObjectRef> + '_ {
        self.state
            .static_sources
            .iter()
            .copied()
            .filter(move |&id| {
                self.state.objects[id as usize].controller == player
                    && self.active_rule_fragment(id, |fragment| {
                        matches!(
                            fragment,
                            crate::cards::StaticAbilityFragment::SkipEmptyLibraryDraws
                        )
                    })
            })
            .map(|id| self.object_ref(id))
    }

    pub(super) fn card_drawn(&mut self, player: Player, object: ObjectRef) {
        let first_in_own_draw_step = self.state.step == Step::Draw
            && self.state.active == player
            && !self.state.players[player.index()].drew_in_own_draw_step;
        if first_in_own_draw_step {
            self.state.players[player.index()].drew_in_own_draw_step = true;
        }
        let count = &mut self.state.players[player.index()].cards_drawn_this_turn;
        *count = count.checked_add(1).capacity("draw ordinal exhausted");
        let event = DrawTriggerView {
            player,
            ordinal: *count,
        };
        let sources = self.indexed_trigger_sources(&self.state.draw_sources);
        for (source, grant) in sources {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                let applies = match ability.condition.event() {
                    TriggerCondition::CardDrawn { relation, ordinal } => {
                        ordinal.is_none_or(|n| n == event.ordinal)
                            && match relation {
                                CastRelation::You => source.controller == player,
                                CastRelation::Opponent => source.controller != player,
                                CastRelation::Any => true,
                            }
                    }
                    TriggerCondition::FirstCardDrawnInOwnDrawStep => {
                        first_in_own_draw_step && source.controller == player
                    }
                    _ => false,
                };
                if applies && self.queue_trigger_from(&source, index, grant.map(Box::new)) {
                    let packet = self.state.pending_trigger_mut();
                    packet.draw_event = Some(event);
                    packet.refer_objects([object]);
                }
            }
        }
    }
}
