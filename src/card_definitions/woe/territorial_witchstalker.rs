pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
                1,
            ),
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        },
        &[
            Instruction::grow(Subject::Source, 1, 0),
            Instruction::AttackWithoutDefenderThisTurn,
        ],
    )],
    ..CardRules::EMPTY
};
