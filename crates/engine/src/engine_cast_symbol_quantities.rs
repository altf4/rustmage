//! Retain a cast event for programs consuming its identity, mana value or symbols.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn selected(program: &[Instruction]) -> bool {
    selected_for(program, false)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn uses_cave_mana(card: Card) -> bool {
    card.triggers()
        .iter()
        .any(|ability| selected_for(ability.program, true))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn selected_for(program: &[Instruction], cave_only: bool) -> bool {
    linear::instructions(program).any(|instruction| {
        (!cave_only
            && matches!(
                instruction,
                Instruction::AddCastEntryCounters { .. }
                    | Instruction::AddCastEntryCountersForControlledSubtypes { .. }
                    | Instruction::GrantCastRebound
                    | Instruction::ExileResolvingCastThenReturnAtEndStep { .. }
                    | Instruction::GrantCastSpellHaste
                    | Instruction::GrantCastSpellKeywords(_)
                    | Instruction::GrantCastSpellTrigger(_)
                    | Instruction::GrantCastPlotOnResolution
                    | Instruction::ProhibitOpponentCastEventManaValueUntilNextTurn
            ))
            || instruction.reads_amount(|value| match value {
                AmountValue::CaveManaSpent => true,
                AmountValue::ManaSpent
                | AmountValue::TreasureManaSpent
                | AmountValue::SnowManaSpent
                | AmountValue::ManaSpentOfColor(_)
                | AmountValue::ColorsSpent
                | AmountValue::SpellColors
                | AmountValue::NoncreatureSpellsCastByCastingPlayer
                | AmountValue::CastSpellManaValue
                | AmountValue::CastSpellManaSymbols(_) => !cave_only,
                _ => false,
            })
    })
}
