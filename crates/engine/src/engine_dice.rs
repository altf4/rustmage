//! Numerical dice and the public events retained by their result tables and triggers.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::{DiceRollSpec, StaticAbilityFragment};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DiceRollView {
    pub sequence: u64,
    pub player: Player,
    pub sides: u16,
    /// Simultaneously rolled dice of the same kind have no distinct identities.
    /// Both lists are sorted by the unmodified face. Only `kept` dice count as rolled.
    pub kept: Vec<u16>,
    pub ignored: Vec<u16>,
    /// Add this signed modifier to each kept face to obtain its result.
    pub modifier: i64,
}

impl DiceRollView {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + std::mem::size_of_val(self.kept.as_slice())
            + std::mem::size_of_val(self.ignored.as_slice())
    }

    fn highest_result(&self) -> i64 {
        i64::from(
            *self
                .kept
                .last()
                .expect("a dice group keeps at least one die"),
        ) + self.modifier
    }
}

/// The group's highest modified result for a one-or-more trigger, or the
/// particular die's modified result for a natural-face trigger.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DiceTriggerView {
    pub sequence: u64,
    pub player: Player,
    pub result: i64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn extra_dice(&self, player: Player) -> usize {
        let world = self.characteristic_query();
        let mut extra = 0;
        for (id, object) in self.state.objects.iter().enumerate() {
            if object.zone != Zone::Battlefield || object.controller != player {
                continue;
            }
            let id = id as CardId;
            let definition = world.recipe(id).definition;
            for (index, group) in definition.static_ability_groups().iter().enumerate() {
                let count = group
                    .fragments
                    .iter()
                    .filter(|fragment| {
                        matches!(fragment, StaticAbilityFragment::RollExtraDieIgnoreLowest)
                    })
                    .count();
                if count > 0 && world.continuous_group_available(self.object_ref(id), index, group)
                {
                    extra += count;
                }
            }
        }
        extra
    }

    pub(super) fn roll_dice(&mut self, item: &SpellView, spec: DiceRollSpec) {
        let player = item.controller;
        let modifier = if spec.subtract_hand_size {
            -i64::try_from(self.hand_count(player)).capacity("hand size exceeds signed result")
        } else {
            0
        };
        // All AFR replacement instances add one die of this same kind and ignore
        // one lowest face. Their order, and the identity of tied dice, are immaterial.
        let extra = self.extra_dice(player);
        let total = usize::from(spec.count.get())
            .checked_add(extra)
            .capacity("dice count exhausted");
        let sides = spec.sides.get();
        let mut faces: Vec<u16> = (0..total)
            .map(|_| self.state.rng.below(u64::from(sides)) as u16 + 1)
            .collect();
        faces.sort_unstable();
        let (kept, ignored) = if extra == 0 {
            (faces, Vec::new())
        } else {
            let kept = faces.split_off(extra);
            (kept, faces)
        };
        let sequence = self.state.last_dice_roll.as_deref().map_or(1, |roll| {
            roll.sequence
                .checked_add(1)
                .capacity("dice sequence exhausted")
        });
        let roll = DiceRollView {
            sequence,
            player,
            sides,
            kept,
            ignored,
            modifier,
        };
        let resolution = self.state.resolving.as_mut().unwrap();
        let instruction = resolution
            .pc
            .checked_sub(1)
            .expect("executing roll instruction");
        resolution
            .facts
            .get_or_insert_with(Default::default)
            .die_roll = Some((instruction, roll.highest_result()));
        self.dispatch_dice_triggers(&roll);
        self.state.last_dice_roll = Some(Box::new(roll));
    }

    fn dispatch_dice_triggers(&mut self, roll: &DiceRollView) {
        // The scan is confined to the roll event. Ordinary games and unrelated
        // zone changes do not maintain an extra index for this rare mechanic.
        for index in 0..self.state.objects.len() {
            let id = index as CardId;
            let object = &self.state.objects[index];
            if !matches!(object.zone, Zone::Battlefield | Zone::Graveyard)
                || object.controller != roll.player
                || !self.has_trigger(id, |ability| {
                    matches!(
                        ability.condition.event(),
                        TriggerCondition::YouRolledDice | TriggerCondition::YouRolledNatural(_)
                    )
                })
            {
                continue;
            }
            let source = self.object_view(id);
            for (index, ability) in source.trigger_templates() {
                self.queue_dice_trigger(roll, &source, index, ability.condition, None);
            }
        }
        let grants = self
            .state
            .temporary_abilities
            .as_deref()
            .into_iter()
            .flatten()
            .filter(|row| {
                self.object_ref(row.recipient.card) == row.recipient
                    && self.on_battlefield(row.recipient.card)
                    && self.state.objects[row.recipient.card as usize].controller == roll.player
            })
            .copied()
            .collect::<Vec<_>>();
        for row in grants {
            let index = usize::from(row.ability);
            let condition = row.granting_card.triggers()[index].condition;
            let source = self.object_view(row.recipient.card);
            self.queue_dice_trigger(roll, &source, index, condition, Some(row.context()));
        }
    }

    fn queue_dice_trigger(
        &mut self,
        roll: &DiceRollView,
        source: &ObjectView,
        index: usize,
        condition: TriggerCondition,
        grant: Option<AttachmentTriggerView>,
    ) {
        let (instances, result) = match condition.event() {
            TriggerCondition::YouRolledDice => (1, roll.highest_result()),
            TriggerCondition::YouRolledNatural(face) => (
                roll.kept.iter().filter(|&&kept| kept == face).count(),
                i64::from(face) + roll.modifier,
            ),
            _ => return,
        };
        for _ in 0..instances {
            if self.queue_trigger_from(source, index, grant.map(Box::new)) {
                self.state.pending_triggers.last_mut().unwrap().dice_event =
                    Some(Box::new(DiceTriggerView {
                        sequence: roll.sequence,
                        player: roll.player,
                        result,
                    }));
            }
        }
    }

    pub(super) fn complete_dice_repeat(&mut self, accept: bool) -> bool {
        let Some(resolution) = self.state.resolving.as_mut() else {
            return false;
        };
        if !matches!(self.state.pending, Pending::EffectOptional { .. })
            || resolution
                .pc
                .checked_sub(1)
                .and_then(|index| resolution.program.get(index))
                != Some(&Instruction::MayRollAgain)
        {
            return false;
        }
        if accept {
            let (pc, _) = resolution
                .facts
                .as_deref()
                .and_then(|facts| facts.die_roll)
                .expect("roll-again offer requires an earlier roll in the same resolution");
            resolution.pc = pc;
        }
        self.run_program();
        true
    }
}
