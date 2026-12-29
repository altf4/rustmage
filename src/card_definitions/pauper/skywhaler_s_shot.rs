pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerAtLeast(3),
        }),
        &[Instruction::Destroy, Instruction::scry(1)],
    ),
    ..CardRules::EMPTY
};
