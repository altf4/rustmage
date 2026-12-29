const CONTROLLED_BIRDS: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Bird"),
    ..CountFilter::controlled(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::If {
                guard: StepGuard::at_least(CONTROLLED_BIRDS, 1),
                skip: 2,
            },
            Instruction::counter_unless_pay(CounterSubject::Targets, 4),
            Instruction::Skip(1),
            Instruction::counter_unless_pay(CounterSubject::Targets, 2),
        ],
    ),
    ..CardRules::EMPTY
};
