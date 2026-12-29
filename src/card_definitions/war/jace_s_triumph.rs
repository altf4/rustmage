pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CountAllKinds(CountFilter {
                    subtype: Some("Jace"),
                    ..CountFilter::controlled(PLANESWALKER_KIND)
                })),
                minimum: 1,
                skip: 2,
            },
            Instruction::draw(3),
            Instruction::Skip(1),
            Instruction::draw(2),
        ],
    ),
    ..CardRules::EMPTY
};
