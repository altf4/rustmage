pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 3,
                toughness: 3,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::TRAMPLE,
            },
        )],
    ),
    ..CardRules::EMPTY
};
