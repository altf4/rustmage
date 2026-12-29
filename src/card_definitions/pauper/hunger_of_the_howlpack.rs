pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::If {
                guard: StepGuard::CreatureDied,
                skip: 2,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
            Instruction::Skip(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
        ],
    ),
    ..CardRules::EMPTY
};
