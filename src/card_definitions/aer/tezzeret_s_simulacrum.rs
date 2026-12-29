pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::OPPONENT),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Tezzeret"),
                    ..CountFilter::controlled(PLANESWALKER_KIND)
                })),
                minimum: 1,
                skip: 2,
            },
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(3)),
            Instruction::Skip(1),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    )],
    ..CardRules::EMPTY
};
