pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter::CREATURE],
            predicates: &[TargetPredicate::WithoutKinds(16)],
            effect: BattlefieldGroupEffect::Grow {
                power: -1,
                toughness: -1,
                amount: AmountValue::Fixed(1),
            },
        }],
    ),
    ..CardRules::EMPTY
};
