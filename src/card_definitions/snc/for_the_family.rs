pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
                minimum: 4,
                skip: 2,
            },
            Instruction::grow(Subject::Targets, 4, 4),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, 2, 2),
        ],
    ),
    ..CardRules::EMPTY
};
