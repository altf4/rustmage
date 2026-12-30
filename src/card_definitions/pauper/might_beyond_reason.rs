pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                skip: 2,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
            Instruction::Skip(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
        ],
    ),
    ..CardRules::EMPTY
};
