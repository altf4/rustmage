//! Declared target shares stay attached to their exact occurrence through resolution.
use super::*;

#[cfg(feature = "test-support")]
thread_local! {
    static DAMAGE_MEMBERSHIP_ROWS: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_damage_membership_rows() -> (usize, usize) {
        DAMAGE_MEMBERSHIP_ROWS.replace((0, 0))
    }
}

#[cfg(feature = "test-support")]
pub(super) fn record_damage_membership_rows(targets: usize, permanents: usize) {
    let (old_targets, old_permanents) = DAMAGE_MEMBERSHIP_ROWS.get();
    DAMAGE_MEMBERSHIP_ROWS.set((old_targets + targets, old_permanents + permanents));
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TargetAllocation {
    pub target: BoundTarget,
    pub amount: u64,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TargetAmountChoiceView {
    pub target: BoundTarget,
    pub remaining: u64,
    pub minimum: u64,
    pub maximum: u64,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    /// A division belongs to the target group its instruction reads on resolution.
    fn division_instruction(&self) -> Option<(u16, Instruction)> {
        let mut group = 0;
        for &instruction in self.program()?.1 {
            match instruction {
                Instruction::SelectGroup(selected) => group = selected,
                Instruction::DamageDivided { .. }
                | Instruction::DamageDividedScaled(_)
                | Instruction::DamageDividedScaledRememberCreatures(_)
                | Instruction::DistributeCounters { .. }
                | Instruction::DistributeCountersX { .. }
                | Instruction::DistributeCountersScaled { .. } => {
                    return Some((group, instruction));
                }
                _ => {}
            }
        }
        None
    }
    fn division(&self) -> Option<(u16, u64)> {
        let (group, instruction) = self.division_instruction()?;
        let total = match instruction {
            Instruction::DamageDivided { total }
            | Instruction::DistributeCounters { total, .. } => u64::from(total),
            Instruction::DistributeCountersX { .. } => u64::from(self.x?),
            Instruction::DamageDividedScaled(_)
            | Instruction::DamageDividedScaledRememberCreatures(_)
            | Instruction::DistributeCountersScaled { .. } => {
                *self.announced_division.as_deref()?
            }
            _ => unreachable!(),
        };
        Some((group, total))
    }
    pub(super) fn division_total(&self) -> Option<u64> {
        self.division().map(|(_, total)| total)
    }
    pub(super) fn has_scaled_division(&self) -> bool {
        self.scaled_division_amount().is_some()
    }
    fn scaled_division_amount(&self) -> Option<AmountValue> {
        match self.division_instruction()?.1 {
            Instruction::DamageDividedScaled(amount)
            | Instruction::DamageDividedScaledRememberCreatures(amount)
            | Instruction::DistributeCountersScaled { total: amount, .. } => Some(amount),
            _ => None,
        }
    }
    pub(super) fn chosen_x_division_amount(&self) -> Option<AmountValue> {
        self.scaled_division_amount().filter(|amount| {
            matches!(
                amount,
                AmountValue::ChosenX | AmountValue::ChosenXWithThresholdMultiplier { .. }
            )
        })
    }
    pub(super) fn allocate_single_target(&mut self) {
        if let Some((group, amount)) = self.division() {
            let mut recipients = self.targets.iter().filter(|bound| bound.group == group);
            if let Some(&target) = recipients.next()
                && recipients.next().is_none()
            {
                self.target_allocations = Some(Box::new(vec![TargetAllocation { target, amount }]));
            }
        }
    }
    pub(super) fn retarget_allocation(
        &mut self,
        template: &SpellView,
        index: usize,
        new: BoundTarget,
    ) {
        // Targets are sorted when the spell is committed. Shares remain in declaration
        // order. Identify the slot on the original packet even if two edits temporarily
        // give it the same recipient as a different slot.
        if let Some(rows) = &mut self.target_allocations
            && let Some(original) = &template.target_allocations
            && let Some(share) = original
                .iter()
                .position(|row| row.target == template.targets[index])
        {
            rows[share].target = new;
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn capture_division(&self, item: &mut SpellView) {
        if item.announced_division.is_some() {
            return;
        }
        if let Some(value) = item.scaled_division_amount() {
            item.announced_division = Some(Box::new(
                u64::try_from(self.item_amount(value, item))
                    .capacity("announced division representation exhausted"),
            ));
        }
    }
    pub(super) fn capture_announcement_division(&mut self) {
        if !self
            .state
            .announcing
            .as_ref()
            .or_rollback("active announcement")
            .item
            .has_scaled_division()
        {
            return;
        }
        let mut item = self.state.active_announcement().item.clone();
        self.capture_division(&mut item);
        let plan = self.target_spec(&item);
        let a = self.state.active_announcement_mut();
        a.item.announced_division = item.announced_division;
        a.plan = plan;
    }
    pub(super) fn target_amount_choice(&self) -> Option<TargetAmountChoiceView> {
        self.check_work(|| self.read_target_amount_choice())
            .flatten()
    }
    fn read_target_amount_choice(&self) -> Option<TargetAmountChoiceView> {
        if !matches!(self.state.pending, Pending::TargetAmount { .. }) {
            return None;
        }
        let item = &self.state.announcing.as_ref()?.item;
        let (group, total) = item.division()?;
        let selected = item
            .target_allocations
            .as_deref()
            .map_or(&[][..], |v| v.as_slice());
        let used = legality_work::rows(selected)
            .iter()
            .try_fold(0u64, |sum, row| sum.checked_add(row.amount))
            .capacity("declared division exhausted");
        let mut recipients = legality_work::rows(&item.targets)
            .iter()
            .filter(|bound| bound.group == group);
        let target = *recipients.nth(selected.len())?;
        let others = u64::try_from(recipients.count()).ok()?;
        let remaining = total.checked_sub(used)?;
        Some(TargetAmountChoiceView {
            target,
            remaining,
            minimum: if others == 0 { remaining } else { 1 },
            maximum: remaining - others,
        })
    }
    pub(super) fn start_target_amounts(&mut self) -> bool {
        let item = &self.state.active_announcement().item;
        if let Some((group, _)) = item.division()
            && item.target_allocations.as_deref().map_or(0, |v| v.len())
                < item
                    .targets
                    .iter()
                    .filter(|bound| bound.group == group)
                    .count()
        {
            self.state.pending = Pending::TargetAmount {
                player: item.controller,
            };
            true
        } else {
            false
        }
    }
    pub(super) fn choose_target_amount(&mut self, amount: u64) {
        let choice = self
            .target_amount_choice()
            .or_rollback("announced division");
        let a = self.state.active_announcement_mut();
        a.item
            .target_allocations
            .get_or_insert_with(Default::default)
            .push(TargetAllocation {
                target: choice.target,
                amount,
            });
        self.state.pending = Pending::Targets {
            player: a.item.controller,
        };
        self.finish_announcement();
    }
    pub(super) fn damage_divided(&mut self, item: &SpellView, remember_creatures: bool) {
        let source = self.program_damage_source(item);
        let events = item
            .target_allocations
            .as_deref()
            .map_or_else(Vec::new, |allocations| {
                let mut targets = linear::IdIndex::default();
                let mut alternate_refs = linear::IdMap::<linear::IdSet>::default();
                #[cfg(feature = "test-support")]
                record_damage_membership_rows(item.targets.len() + allocations.len(), 0);
                for (index, target) in legality_work::rows(&item.targets).iter().enumerate() {
                    let key = linear::bound(target);
                    if let Some(first) = targets.insert(key, index)
                        && item.targets[first].object != target.object
                    {
                        // Copies and retargets retain exact bound references.
                        alternate_refs
                            .entry(key)
                            .insert(linear::identity(target.object));
                    }
                }
                legality_work::rows(allocations)
                    .iter()
                    .filter(|row| {
                        let key = linear::bound(&row.target);
                        targets
                            .get(key)
                            .is_some_and(|index| item.targets[index] == row.target)
                            || alternate_refs.get(key).is_some_and(|refs| {
                                refs.contains(linear::identity(row.target.object))
                            })
                    })
                    .filter(|row| self.same_target_object(row.target))
                    .map(|row| DamageEvent {
                        source,
                        target: row.target.target,
                        amount: i128::from(row.amount),
                        combat: false,
                        preventable: true,
                    })
                    .collect()
            });
        let remembering = remember_creatures.then(|| {
            self.state
                .active_resolution_mut()
                .facts
                .get_or_insert_with(Default::default)
                .damage = Some(programs::RememberedDamage {
                permanents: Some(Default::default()),
                creatures_only: true,
                ..Default::default()
            });
            item.id
        });
        self.apply_damage_batch_recording(&events, remembering);
    }
}
