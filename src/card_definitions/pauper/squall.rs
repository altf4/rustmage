pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter::CREATURE],
            predicates: &[TargetPredicate::Keyword(Keywords::FLYING)],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(2),
                players: None,
                target_amount: 0,
            },
        }],
    ),
    ..CardRules::EMPTY
};
