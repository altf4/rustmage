pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter::YOUR_CREATURE],
            predicates: &[TargetPredicate::Colors(1)],
            effect: BattlefieldGroupEffect::Grow {
                power: 2,
                toughness: 2,
                amount: AmountValue::Fixed(1),
            },
        }],
    ),
    ..CardRules::EMPTY
};
