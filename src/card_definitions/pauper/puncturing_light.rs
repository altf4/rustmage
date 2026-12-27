pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::AttackingOrBlocking,
            },
            predicate: &TargetPredicate::PowerAtMost(3),
        }),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
