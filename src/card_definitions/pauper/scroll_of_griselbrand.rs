pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::OPPONENT),
        &[
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Demon"),
                    ..CountFilter::controlled(0)
                })),
                minimum: 1,
                skip: 1,
            },
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(3)),
        ],
    )],
    ..CardRules::EMPTY
};
