pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, -4, 0),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Sum(&[
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        subtype: Some("Fish"),
                        ..CountFilter::controlled(0)
                    })),
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        subtype: Some("Octopus"),
                        ..CountFilter::controlled(0)
                    })),
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        subtype: Some("Otter"),
                        ..CountFilter::controlled(0)
                    })),
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        subtype: Some("Seal"),
                        ..CountFilter::controlled(0)
                    })),
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        subtype: Some("Serpent"),
                        ..CountFilter::controlled(0)
                    })),
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        subtype: Some("Whale"),
                        ..CountFilter::controlled(0)
                    })),
                ]),
                minimum: 1,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
