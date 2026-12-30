pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlocked,
        &[Instruction::PreventCombatDamageFromPowerAtMostThisTurn(
            i128::MAX,
        )],
    )],
    ..CardRules::EMPTY
};
