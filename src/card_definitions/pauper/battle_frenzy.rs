pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::YOURS, 1, 0),
            Instruction::AffectBattlefieldGroup {
                filters: &[BattlefieldFilter::YOUR_CREATURE],
                predicates: &[TargetPredicate::Colors(16)],
                effect: BattlefieldGroupEffect::Grow {
                    power: 0,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
