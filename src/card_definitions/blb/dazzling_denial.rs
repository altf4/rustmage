const CONTROLLED_BIRDS: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Bird"),
    basic: false,
    other: false,
    cards_only: false,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: CONTROLLED_BIRDS,
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::counter_unless_pay(CounterSubject::Targets, 4),
            Instruction::Skip(1),
            Instruction::counter_unless_pay(CounterSubject::Targets, 2),
        ],
    ),
    ..CardRules::EMPTY
};
