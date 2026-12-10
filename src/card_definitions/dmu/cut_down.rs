pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::PowerPlusToughnessAtMost(5),
        })),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
