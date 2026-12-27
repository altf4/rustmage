pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
            },
            min: 0,
            max: 3,
        }),
        &[Instruction::Tap],
    ),
    ..CardRules::EMPTY
};
