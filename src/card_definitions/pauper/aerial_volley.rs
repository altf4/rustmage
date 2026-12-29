pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(
            1,
            3,
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            },
        ),
        &[Instruction::DamageDivided {
            total: AmountValue::Fixed(3),
            remember_creatures: false,
        }],
    ),
    ..CardRules::EMPTY
};
