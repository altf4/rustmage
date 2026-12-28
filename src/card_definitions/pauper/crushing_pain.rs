pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Damaged,
        }),
        &[Instruction::Damage(6)],
    ),
    ..CardRules::EMPTY
};
