pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::at_least(
                StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
                1,
            ),
            event: &TriggerCondition::YouAttack,
        },
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
