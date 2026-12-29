pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::CREATURES,
            BattlefieldGroupEffect::Modify {
                power: -1,
                toughness: -1,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    1 | 2 | 16 | 32 | 64 | 256,
                ))),
                keywords: Keywords::NONE,
            },
        )],
    ),
    ..CardRules::EMPTY
};
