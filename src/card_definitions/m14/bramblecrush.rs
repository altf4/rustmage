pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
        }),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};
