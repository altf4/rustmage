//! Retain a cast event for programs consuming its identity, mana value or symbols.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn amount(value: AmountValue, cave_only: bool) -> bool {
    value.any_leaf(|value| match value {
        AmountValue::CaveManaSpent => true,
        AmountValue::ManaSpent
        | AmountValue::TreasureManaSpent
        | AmountValue::SnowManaSpent
        | AmountValue::ManaSpentOfColor(_)
        | AmountValue::SpellColors
        | AmountValue::CastSpellManaValue
        | AmountValue::CastSpellManaSymbols(_) => !cave_only,
        _ => false,
    })
}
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
    linear::instructions(program).any(|instruction| match *instruction {
        Instruction::SelectLibraryTo(effect)
        | Instruction::SelectLibraryToHandRememberCount(effect)
        | Instruction::SelectLibraryToHandGainLifeIfLegendary { effect, .. }
        | Instruction::SelectLibraryToExileRemember(effect)
        | Instruction::SelectLibraryToRememberEntryCount { effect, .. }
        | Instruction::SelectLibraryThenMayTransform(effect)
        | Instruction::SelectLibraryThenReflexiveEquipment { effect, .. }
        | Instruction::SelectLibraryThenReflexiveEntry { effect, .. } => effect
            .sampled_amounts()
            .any(|value| amount(value, cave_only)),
        Instruction::AddCastEntryCounters { amount: value, .. } => {
            !cave_only || amount(value, cave_only)
        }
        Instruction::AddCastEntryCountersForControlledSubtypes { .. }
        | Instruction::GrantCastRebound
        | Instruction::ExileResolvingCastThenReturnAtEndStep { .. }
        | Instruction::GrantCastSpellHaste
        | Instruction::GrantCastSpellKeywords(_)
        | Instruction::GrantCastSpellTrigger(_)
        | Instruction::GrantCastPlotOnResolution
        | Instruction::ProhibitOpponentCastEventManaValueUntilNextTurn => !cave_only,
        Instruction::CreateTokensEnteringWithCounters { counters, .. } => {
            counters.any_leaf(|value| match value {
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
        }
        Instruction::UpToTargets(value)
        | Instruction::DiscoverScaled(value)
        | Instruction::CastLibraryTopBelowManaValue(value)
        | Instruction::RevealLibraryTopMayCastFreeUpTo(value)
        | Instruction::CastHandPermanentFreeUpTo(value)
        | Instruction::CastHandPermanentFreeAtManaValue(value)
        | Instruction::IfAmountAtLeast { value, .. }
        | Instruction::IfAmountParity { value, .. }
        | Instruction::PutLandCards { maximum: value, .. }
        | Instruction::PutHandFilteredUpTo { maximum: value, .. }
        | Instruction::IfTargetManaValueAtMostAmount { maximum: value, .. }
        | Instruction::DestroyTargetsAtMostManaValue(value)
        | Instruction::ChooseGraveyardCreatureReturnTappedAtMost(value)
        | Instruction::ChooseGraveyardPermanentReturnAtMost { amount: value, .. }
        | Instruction::DamageBattlefieldScaled { amount: value, .. }
        | Instruction::DamageCreaturesWithKeyword { amount: value, .. }
        | Instruction::DestroyManaValueExactly { amount: value, .. }
        | Instruction::DiscardScaled(_, value)
        | Instruction::SearchScaled { maximum: value, .. }
        | Instruction::DrawThenDiscardIfDrew { amount: value, .. }
        | Instruction::SetCreatureForm { base: value, .. }
        | Instruction::ScryScaled(value)
        | Instruction::AnimateTargetsScaled { size: value, .. }
        | Instruction::AnimateTargetsScaledKeepingColors { size: value, .. }
        | Instruction::MoveCountersFromSource { amount: value, .. }
        | Instruction::RevealTargetHandSubsetDiscard(value)
        | Instruction::DrawScaled(_, value)
        | Instruction::DrawRemembered(value)
        | Instruction::MayMillAmount(value)
        | Instruction::Mill(_, MillAmount::Amount(value))
        | Instruction::GainLifeScaled(_, value)
        | Instruction::LoseLifeScaled(_, value)
        | Instruction::DrainLifeScaled(value)
        | Instruction::LoseOpponentGainSame(value)
        | Instruction::DamageScaled(value)
        | Instruction::DamageAllTargetsScaled(value)
        | Instruction::DamageRememberPlayersScaled(value)
        | Instruction::DamageWithControllerScaled {
            controller_damage: value,
            ..
        }
        | Instruction::AddColorlessScaled(value)
        | Instruction::AddColorlessScaledFor(_, value)
        | Instruction::AddManaScaled { amount: value, .. }
        | Instruction::AddManaChosenScaled { amount: value, .. }
        | Instruction::AddCombatRedScaled(value)
        | Instruction::Mobilize { amount: value, .. }
        | Instruction::CounterUnlessPayScaled { amount: value, .. }
        | Instruction::PutCountersScaled { amount: value, .. }
        | Instruction::PutPlayerCountersScaled { amount: value, .. }
        | Instruction::PutPermanentCountersScaled { amount: value, .. }
        | Instruction::PutPermanentCountersWithColors { amount: value, .. }
        | Instruction::PutLegendaryPermanentCountersScaled { amount: value, .. }
        | Instruction::PutNamedPermanentCountersScaled { amount: value, .. }
        | Instruction::PutOtherNamedPermanentCountersScaled { amount: value, .. }
        | Instruction::GrowScaled { amount: value, .. }
        | Instruction::GrowFilteredScaled { amount: value, .. }
        | Instruction::GrowCreaturesScaled { amount: value, .. }
        | Instruction::BoostPlayerCreaturesByAmount { amount: value, .. }
        | Instruction::GrowPermanentGroupScaled { amount: value, .. }
        | Instruction::CreateTokensScaled { amount: value, .. }
        | Instruction::CreateTokensForScaled { amount: value, .. }
        | Instruction::CreateTokensRepeated { amount: value, .. }
        | Instruction::CreateTokensWithSourceDeparture { amount: value, .. }
        | Instruction::EndureScaled { amount: value, .. }
        | Instruction::CreateSquareTokenThenCleanup { size: value, .. }
        | Instruction::CreateSizedToken { size: value, .. }
        | Instruction::CreateSizedTokenForTargetPlayer { size: value, .. }
        | Instruction::CreateTokensWithCounters {
            counters: value, ..
        }
        | Instruction::CreateTokensThenCounters {
            counters: value, ..
        } => amount(value, cave_only),
        _ => false,
    })
}
