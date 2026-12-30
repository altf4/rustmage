pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::opposing_permanent(
                CREATURE_KIND | PLANESWALKER_KIND,
            )),
        ]),
        &[
            Instruction::power_damage(&[0], 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Eldrazi"),
                    ..CountFilter::controlled(0)
                })),
                minimum: 1,
                skip: 1,
            },
            Instruction::gain_life(3),
        ],
    ),
    ..CardRules::EMPTY
};
