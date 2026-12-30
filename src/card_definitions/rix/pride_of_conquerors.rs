pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Ascend,
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Sum(&[
                        AmountValue::Fixed(1),
                        AmountValue::Stat(StatValue::HasCitysBlessing),
                    ]),
                    keywords: Keywords::NONE,
                },
            ),
        ],
    ),
    ..CardRules::EMPTY
};
