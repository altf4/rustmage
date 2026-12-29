pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Rat"),
                        ..CountFilter::controlled(0)
                    }),
                    1,
                ),
                skip: 1,
            },
            Instruction::surveil(2),
        ],
    ),
    ..CardRules::EMPTY
};
