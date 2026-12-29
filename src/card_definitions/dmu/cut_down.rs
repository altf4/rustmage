pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerPlusToughnessAtMost(5),
        }),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
