pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::GraveyardCardTypes,
                    minimum: Some(4),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
            Instruction::Skip(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
        ],
    ),
    ..CardRules::EMPTY
};
