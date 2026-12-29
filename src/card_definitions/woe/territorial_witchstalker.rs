pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Threshold {
                value: StepValue::GreatestCreaturePower,
                minimum: Some(4),
                maximum: None,
            },
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow(Subject::Source, 1, 0),
            Instruction::AttackWithoutDefenderThisTurn,
        ],
    }],
    ..CardRules::EMPTY
};
