pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 0,
                toughness: 5,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::REACH,
            },
        )],
    ),
    ..CardRules::EMPTY
};
