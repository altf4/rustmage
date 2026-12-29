pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        &[
            Instruction::draw(1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Angel"),
                    ..CountFilter::controlled(0)
                })),
                minimum: 1,
                skip: 1,
            },
            Instruction::gain_life(5),
        ],
    )],
    ..CardRules::EMPTY
};
