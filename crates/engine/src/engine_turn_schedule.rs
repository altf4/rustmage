//! Source-independent extra turns and inserted end steps (CR500.7–9).
use super::*;

fn single_turn(count: &u64) -> bool {
    *count == 1
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ExtraTurnView {
    pub player: Player,
    /// Number of turns remaining from this insertion. The current turn is
    /// always a singleton. A missing count in a serialized view means one.
    #[serde(skip_serializing_if = "single_turn")]
    pub count: u64,
    pub power_up_prohibited: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub damage_prevention_prohibited: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_trigger: Option<Box<SpellView>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TurnScheduleView {
    /// The most recently added row is taken first, one actual turn at a time.
    pub pending: Vec<ExtraTurnView>,
    pub current: Option<ExtraTurnView>,
    pub normal_successor: Player,
}
impl TurnScheduleView {
    /// Interrupt a run for one actual turn or a replacement decision. New
    /// insertions go above its remainder, preserving the ordinary successor.
    pub(super) fn take_one(&mut self) -> Option<ExtraTurnView> {
        let turn = self.pending.last_mut()?;
        if turn.count == 1 {
            return self.pending.pop();
        }
        turn.count -= 1;
        Some(ExtraTurnView {
            count: 1,
            ..turn.clone()
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(s: &Option<Box<TurnScheduleView>>) -> usize {
    s.as_ref().map_or(0, |s| {
        std::mem::size_of::<TurnScheduleView>()
            + s.pending.len() * std::mem::size_of::<ExtraTurnView>()
            + s.pending
                .iter()
                .chain(s.current.iter())
                .filter_map(|turn| turn.end_trigger.as_deref())
                .map(|trigger| std::mem::size_of::<SpellView>() + trigger.owned_bytes())
                .sum::<usize>()
    })
}
/// Additional end steps have the same priority and triggers as the first.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct AdditionalEndStepsView {
    pub pending: u64,
    pub current_is_additional: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn add_end_step_if_first(&mut self) {
        if self.state.step != Step::End {
            return;
        }
        let schedule = &mut self
            .state
            .combat_rules
            .get_or_insert_with(Default::default)
            .end_steps;
        if !schedule.current_is_additional {
            schedule.pending = schedule
                .pending
                .checked_add(1)
                .capacity("additional end step count exhausted");
        }
    }

    pub(super) fn take_additional_end_step(&mut self) -> bool {
        let Some(rules) = &mut self.state.combat_rules else {
            return false;
        };
        let schedule = &mut rules.end_steps;
        if schedule.pending == 0 {
            return false;
        }
        schedule.pending -= 1;
        schedule.current_is_additional = true;
        true
    }

    pub(super) fn add_extra_turns(&mut self, player: Player, count: u64) {
        if count != 0 {
            self.schedule_extra_turn(ExtraTurnView {
                player,
                count,
                power_up_prohibited: false,
                damage_prevention_prohibited: false,
                end_trigger: None,
            });
        }
    }

    pub(super) fn add_extra_turn(&mut self, player: Player, power_up_prohibited: bool) {
        self.schedule_extra_turn(ExtraTurnView {
            player,
            count: 1,
            power_up_prohibited,
            damage_prevention_prohibited: false,
            end_trigger: None,
        });
    }

    pub(super) fn add_extra_turn_with_rules(
        &mut self,
        item: &SpellView,
        end_trigger: Option<u16>,
        damage_prevention_prohibited: bool,
    ) {
        let end_trigger =
            end_trigger.map(|ability| Box::new(self.delayed_step_packet(item, ability, [])));
        self.schedule_extra_turn(ExtraTurnView {
            player: item.controller,
            count: 1,
            power_up_prohibited: false,
            damage_prevention_prohibited,
            end_trigger,
        });
    }

    fn schedule_extra_turn(&mut self, turn: ExtraTurnView) {
        self.state
            .turn_schedule
            .get_or_insert_with(|| {
                Box::new(TurnScheduleView {
                    pending: Vec::new(),
                    current: None,
                    normal_successor: self.state.active.other(),
                })
            })
            .pending
            .push(turn);
    }
    pub(super) fn scheduled_next_turn(&mut self) -> Option<Player> {
        let schedule = self.state.turn_schedule.as_mut()?;
        schedule.current = None;
        while let Some(turn) = schedule.pending.last_mut() {
            let player = turn.player;
            // No other replacement applies here. Spend all unavoidable
            // skips against a single insertion in constant time.
            if let Some(skips) = self.state.turn_skips.as_mut() {
                let spent = skips[player.index()].min(turn.count);
                skips[player.index()] -= spent;
                turn.count -= spent;
                if turn.count == 0 {
                    schedule.pending.pop();
                    continue;
                }
            }
            schedule.current = schedule.take_one();
            return Some(player);
        }
        let next = schedule.normal_successor;
        self.state.turn_schedule = None;
        Some(next)
    }
    pub(super) fn queue_extra_turn_end_trigger(&mut self) {
        if let Some(packet) = self
            .state
            .turn_schedule
            .as_mut()
            .and_then(|schedule| schedule.current.as_mut())
            .and_then(|turn| turn.end_trigger.take())
        {
            self.state.pending_triggers.push(*packet);
        }
    }

    pub(super) fn scheduled_damage_prevention_prohibited(&self) -> bool {
        self.state
            .turn_schedule
            .as_ref()
            .and_then(|schedule| schedule.current.as_ref())
            .is_some_and(|turn| turn.damage_prevention_prohibited)
    }

    pub(super) fn power_up_prohibited_this_turn(&self) -> bool {
        self.state
            .turn_schedule
            .as_ref()
            .and_then(|s| s.current.as_ref())
            .is_some_and(|t| t.power_up_prohibited)
    }
}
