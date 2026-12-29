pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter::controlled(1),
        )))],
    ),
    ..CardRules::EMPTY
};
