pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter::CREATURE],
            predicates: &[TargetPredicate::Blocking],
            effect: BattlefieldGroupEffect::Grow {
                power: 0,
                toughness: 3,
                amount: AmountValue::Fixed(1),
            },
        }],
    ),
    ..CardRules::EMPTY
};
