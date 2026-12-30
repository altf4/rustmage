pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerOrToughnessAtLeast(4),
        }),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};
