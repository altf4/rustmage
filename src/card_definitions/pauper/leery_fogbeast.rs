pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlocked,
        targets: TargetPlan::NONE,
        program: &[Instruction::PreventCombatDamageFromPowerAtMostThisTurn(
            i128::MAX,
        )],
    }],
    ..CardRules::EMPTY
};
