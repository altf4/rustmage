pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::ControlledCreaturePowerAtLeast {
                        minimum: 4,
                        other: false,
                    },
                    1,
                ),
                skip: 1,
            },
            Instruction::DamageCannotBePreventedThisTurn,
            Instruction::damage(2),
        ],
    ),
    ..CardRules::EMPTY
};
