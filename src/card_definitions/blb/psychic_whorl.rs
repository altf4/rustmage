pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        subtype: Some("Rat"),
                        ..CountFilter::controlled(0)
                    }),
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::surveil(2),
        ],
    ),
    ..CardRules::EMPTY
};
