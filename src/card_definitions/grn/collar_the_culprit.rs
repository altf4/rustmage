pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::ToughnessAtLeast(4),
        }),
        &[Instruction::Destroy],
    ),

    ..CardRules::EMPTY
};
