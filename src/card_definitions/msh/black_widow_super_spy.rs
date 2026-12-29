// Direct whole Oracle behavior; the damaged player and ability controller are captured.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileDamagedLibraryUntilNonland,
            Instruction::MayCounterSourceOtherwiseCast,
        ],
    }],
    ..CardRules::EMPTY
};
