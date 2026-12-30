pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            3,
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
            },
        ),
        &[Instruction::Tap(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};
