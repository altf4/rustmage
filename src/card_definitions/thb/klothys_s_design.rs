pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::Stat(StatValue::Devotion(ChoiceColor::Green)),
                keywords: Keywords::NONE,
            },
        )],
    ),
    ..CardRules::EMPTY
};
