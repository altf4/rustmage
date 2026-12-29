pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerAtLeast(4),
        }),
        &[Instruction::DESTROY_WITHOUT_REGENERATION],
    ),
    ..CardRules::EMPTY
};
