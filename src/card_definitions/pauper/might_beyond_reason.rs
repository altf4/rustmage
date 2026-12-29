pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::GraveyardCardTypes, 4),
                skip: 2,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
            Instruction::Skip(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
        ],
    ),
    ..CardRules::EMPTY
};
