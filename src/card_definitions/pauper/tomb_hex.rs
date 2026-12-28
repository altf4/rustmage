pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::LandsEnteredThisTurn,
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: -4,
                toughness: -4,
            },
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: -2,
                toughness: -2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
