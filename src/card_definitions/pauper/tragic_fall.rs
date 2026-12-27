pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::ControllerHandSize,
                    minimum: None,
                    maximum: Some(0),
                },
                skip: 2,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: -13,
                toughness: -13,
            },
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: -3,
                toughness: -3,
            },
        ],
    ),
    ..CardRules::EMPTY
};
