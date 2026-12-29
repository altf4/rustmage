pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::IsDayNight(DayNight::Night)),
                minimum: 1,
                skip: 1,
            },
            Instruction::GrowTargetGroup {
                group: 0,
                power: 2,
                toughness: 0,
            },
            Instruction::power_damage(&[0], 1),
        ],
    ),
    ..CardRules::EMPTY
};
