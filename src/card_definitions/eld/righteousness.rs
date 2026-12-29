pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Blocking,
        }),
        &[Instruction::grow(Subject::Targets, 7, 7)],
    ),
    ..CardRules::EMPTY
};
