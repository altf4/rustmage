pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Huatli"),
                    ..CountFilter::controlled(PLANESWALKER_KIND)
                })),
                minimum: 1,
                skip: 2,
            },
            Instruction::grow(Subject::Targets, 4, 0),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, 2, 0),
        ],
    ),
    ..CardRules::EMPTY
};
