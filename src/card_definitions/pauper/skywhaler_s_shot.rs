pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::PowerAtLeast(3),
        }),
        &[Instruction::Destroy, Instruction::Scry(1)],
    ),
    ..CardRules::EMPTY
};
