pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &object(16),
            predicate: &TargetPredicate::WithoutKinds(1),
        }),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
