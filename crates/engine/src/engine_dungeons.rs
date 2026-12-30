//! The venture marker belongs to the dungeon's owner. Room text and arrows are
//! authored with the dungeon card; the engine handles CR 309 and 701.49.
use super::*;
use crate::cards::StaticAbilityFragment;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DungeonPosition {
    pub object: ObjectRef,
    pub dungeon: Card,
    pub room: u16,
    pub room_name: &'static str,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct DungeonPlayerView {
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub has_initiative: bool,
    pub current: Option<DungeonPosition>,
    /// Counts in order of first completion. Re-entering a dungeon starts a fresh marker.
    pub completed: Vec<(Card, u64)>,
    pub ventured_this_turn: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind")]
pub enum DungeonChoiceView {
    Dungeon { choices: &'static [Card] },
    Room { choices: Vec<(u16, &'static str)> },
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct DungeonState {
    initiative: Option<(Player, &'static [Card; 1])>,
    current: [Option<DungeonPosition>; 2],
    completed: [legality_work::Rows<(Card, u64)>; 2],
    last_venture_turn: [Option<u32>; 2],
}

impl DungeonState {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self
                .completed
                .iter()
                .map(legality_work::Rows::len)
                .sum::<usize>()
                * std::mem::size_of::<(Card, u64)>()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn initiative_holder(&self) -> Option<Player> {
        Some(self.state.dungeons.as_deref()?.initiative?.0)
    }

    pub(super) fn take_initiative(&mut self, player: Player, undercity: &'static [Card; 1]) {
        // CR 727.5. Taking it again still triggers, even without a transfer.
        self.state.dungeons.get_or_insert_default().initiative = Some((player, undercity));
        self.queue_inherent_trigger(SourceLessRule::InitiativeTaken, player);
    }

    pub(super) fn queue_initiative_combat_damage(&mut self, events: &[DamageEvent]) {
        let Some(holder) = self.initiative_holder() else {
            return;
        };
        // Count controllers once per simultaneous, post-prevention batch.
        // The holder controls the trigger, even when the other player takes it.
        let mut dealt = [false; 2];
        for event in events {
            if event.combat
                && event.amount > 0
                && event.target == Target::Player(holder)
                && event.source.facts.is_creature()
            {
                dealt[event.source.controller.index()] = true;
            }
        }
        for player in [Player::P0, Player::P1] {
            if dealt[player.index()] {
                self.queue_inherent_trigger_for(
                    SourceLessRule::InitiativeCombatDamage,
                    holder,
                    player,
                );
            }
        }
    }

    /// CR 727.2 captures "that player" when the ability triggers. Copies and
    /// changes of holder before resolution don't change who gets to venture.
    pub(super) fn resolve_initiative(&mut self, kind: StackKind) -> bool {
        let StackKind::InherentRule {
            rule,
            affected_player,
        } = kind
        else {
            unreachable!()
        };
        let (_, undercity) = self
            .state
            .dungeons
            .as_deref()
            .and_then(|state| state.initiative)
            .or_rollback("initiative designation");
        match rule {
            SourceLessRule::InitiativeCombatDamage => {
                self.take_initiative(affected_player, undercity);
                false
            }
            SourceLessRule::InitiativeUpkeep | SourceLessRule::InitiativeTaken => {
                self.start_venture(affected_player, undercity)
            }
            _ => unreachable!(),
        }
    }

    fn dungeon_position(&self, player: Player) -> Option<DungeonPosition> {
        self.state.dungeons.as_deref()?.current[player.index()]
    }

    pub(super) fn dungeon_exits(&self, player: Player) -> &'static [u16] {
        self.dungeon_position(player).map_or(&[], |position| {
            position.dungeon.dungeon_rooms()[usize::from(position.room)].exits
        })
    }

    pub(super) fn dungeon_choice_view(&self) -> Option<DungeonChoiceView> {
        match self.state.pending {
            Pending::Dungeon { choices, .. } => Some(DungeonChoiceView::Dungeon { choices }),
            Pending::DungeonRoom { player } => {
                let position = self.dungeon_position(player)?;
                let rooms = position.dungeon.dungeon_rooms();
                Some(DungeonChoiceView::Room {
                    choices: self
                        .dungeon_exits(player)
                        .iter()
                        .map(|&i| (i, rooms[usize::from(i)].name))
                        .collect(),
                })
            }
            _ => None,
        }
    }

    pub(super) fn dungeons_view(&self) -> Option<[DungeonPlayerView; 2]> {
        let state = self.state.dungeons.as_deref()?;
        Some(std::array::from_fn(|index| DungeonPlayerView {
            has_initiative: state
                .initiative
                .is_some_and(|(holder, _)| holder.index() == index),
            current: state.current[index],
            completed: state.completed[index].to_vec(),
            ventured_this_turn: state.last_venture_turn[index] == Some(self.state.turn),
        }))
    }

    pub(super) fn dungeons_completed(&self, player: Player, dungeon: Option<Card>) -> i128 {
        self.state.dungeons.as_deref().map_or(0, |state| {
            state.completed[player.index()]
                .iter()
                .filter(|(card, _)| dungeon.is_none_or(|dungeon| dungeon == *card))
                .map(|(_, count)| i128::from(*count))
                .sum()
        })
    }

    pub(super) fn distinct_dungeons_completed(&self, player: Player) -> i128 {
        self.state
            .dungeons
            .as_deref()
            .map_or(0, |state| state.completed[player.index()].len() as i128)
    }

    fn dungeon_rule_providers(
        &self,
        player: Player,
        matches: fn(&StaticAbilityFragment) -> bool,
    ) -> usize {
        self.state
            .static_sources
            .iter()
            .copied()
            .filter(|&id| {
                self.state.objects[id as usize].controller == player
                    && self.active_rule_fragment(id, matches)
            })
            .count()
    }

    /// Returns true when the resolving instruction suspended for a choice.
    pub(super) fn start_venture(&mut self, player: Player, choices: &'static [Card]) -> bool {
        if self
            .state
            .dungeons
            .as_ref()
            .is_some_and(|state| state.last_venture_turn[player.index()] == Some(self.state.turn))
            && self.dungeon_rule_providers(player.other(), |fragment| {
                matches!(fragment, StaticAbilityFragment::OpponentsVentureOncePerTurn)
            }) > 0
        {
            return false;
        }
        if self.dungeon_position(player).is_some() {
            match self.dungeon_exits(player) {
                [] => self.complete_dungeon(player),
                &[room] => {
                    self.advance_dungeon_room(player, room);
                    return false;
                }
                _ => {
                    self.state.pending = Pending::DungeonRoom { player };
                    return true;
                }
            }
        }
        match choices {
            [] => false,
            &[dungeon] => {
                self.enter_dungeon(player, dungeon);
                false
            }
            _ => {
                self.state.pending = Pending::Dungeon { player, choices };
                true
            }
        }
    }

    pub(super) fn choose_dungeon(&mut self, dungeon: Card) {
        let Pending::Dungeon { player, .. } = self.state.pending else {
            unreachable!()
        };
        self.state.pending = Pending::Priority;
        self.enter_dungeon(player, dungeon);
        self.run_program();
    }

    pub(super) fn choose_dungeon_room(&mut self, room: u16) {
        let Pending::DungeonRoom { player } = self.state.pending else {
            unreachable!()
        };
        self.state.pending = Pending::Priority;
        self.advance_dungeon_room(player, room);
        self.run_program();
    }

    fn enter_dungeon(&mut self, player: Player, dungeon: Card) {
        // Reuse a removed physical dungeon. Its prior stack packets still have
        // the old generation and cannot keep this new dungeon in the game.
        let reusable = self.state.objects.iter().position(|object| {
            object.zone == Zone::Outside && object.owner == player && object.card == dungeon
        });
        let id = if let Some(index) = reusable {
            self.state.objects[index].zone = Zone::Command;
            CardId::try_from(index).capacity("dungeon object id exhausted")
        } else {
            self.create_command_object(player, dungeon)
        };
        self.record_dungeon_room(player, self.object_ref(id), dungeon, 0);
    }

    fn advance_dungeon_room(&mut self, player: Player, room: u16) {
        let position = self
            .dungeon_position(player)
            .or_rollback("dungeon before room");
        self.record_dungeon_room(player, position.object, position.dungeon, room);
    }

    fn record_dungeon_room(&mut self, player: Player, object: ObjectRef, dungeon: Card, room: u16) {
        let state = self.state.dungeons.get_or_insert_default();
        state.current[player.index()] = Some(DungeonPosition {
            object,
            dungeon,
            room,
            room_name: dungeon.dungeon_rooms()[usize::from(room)].name,
        });
        state.last_venture_turn[player.index()] = Some(self.state.turn);
        let mut source = self.object_view(object.card);
        source.additional_triggers = self.dungeon_rule_providers(player, |fragment| {
            matches!(
                fragment,
                StaticAbilityFragment::AdditionalOwnedDungeonRoomTrigger
            )
        });
        self.queue_trigger(&source, usize::from(room));
    }

    fn outstanding_dungeon_trigger(&self, object: ObjectRef) -> bool {
        // CR 309.6 refers to every room ability that actually triggered from this
        // incarnation, including earlier rooms still on the stack. A stack copy
        // did not trigger, while each additional occurrence did.
        let still_outstanding = |item: &SpellView| {
            !item.is_copy
                && matches!(item.kind, StackKind::TriggeredAbility { .. })
                && item.source.is_some_and(|source| source.object == object)
        };
        self.state
            .pending_triggers
            .iter()
            .chain(&self.state.ordering_triggers)
            .chain(&self.state.stack)
            .chain(
                self.state
                    .announcing
                    .iter()
                    .map(|announcement| &announcement.item),
            )
            .chain(
                self.state
                    .resolving
                    .iter()
                    .map(|resolution| &resolution.item),
            )
            .any(still_outstanding)
    }

    pub(super) fn dungeons_ready_to_complete(&self) -> [bool; 2] {
        let Some(state) = self.state.dungeons.as_deref() else {
            return [false; 2];
        };
        state.current.map(|position| {
            position.is_some_and(|position| {
                position.dungeon.dungeon_rooms()[usize::from(position.room)]
                    .exits
                    .is_empty()
                    && !self.outstanding_dungeon_trigger(position.object)
            })
        })
    }

    pub(super) fn complete_dungeon(&mut self, player: Player) {
        let state = self
            .state
            .dungeons
            .as_deref_mut()
            .or_rollback("dungeon before completion");
        let position = state.current[player.index()]
            .take()
            .or_rollback("marker before completion");
        let history = &mut state.completed[player.index()];
        if let Some((_, count)) = history
            .iter_mut()
            .find(|(dungeon, _)| *dungeon == position.dungeon)
        {
            *count = count
                .checked_add(1)
                .capacity("dungeon completion count exhausted");
        } else {
            history.push((position.dungeon, 1));
        }
        let object = &mut self.state.objects[position.object.card as usize];
        object.zone = Zone::Outside;
        object.generation = object
            .generation
            .checked_add(1)
            .capacity("dungeon object generation exhausted");

        for (source, grant) in self.indexed_trigger_sources(&self.state.step_sources) {
            if source.controller != player {
                continue;
            }
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() == TriggerCondition::DungeonCompleted {
                    self.queue_trigger_from(&source, index, grant.map(Box::new));
                }
            }
        }
    }
}
