pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter::CREATURE],
            predicates: &[TargetPredicate::Nontoken],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(3),
                players: None,
                target_amount: 0,
            },
        }],
    ),
    ..CardRules::EMPTY
};
