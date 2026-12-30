pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::DESTROY,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND))),
                minimum: 1,
                skip: 1,
            },
            Instruction::DamageTargetController(3),
        ],
    ),
    ..CardRules::EMPTY
};
