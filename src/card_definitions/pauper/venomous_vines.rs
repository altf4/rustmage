pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::Enchanted,
        }),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};
