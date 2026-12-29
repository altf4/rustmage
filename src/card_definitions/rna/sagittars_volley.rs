pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[
            Instruction::Destroy,
            Instruction::AffectBattlefieldGroup {
                filters: &[BattlefieldFilter::OPPOSING_CREATURE],
                predicates: &[TargetPredicate::Keyword(Keywords::FLYING)],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: None,
                    target_amount: 0,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
