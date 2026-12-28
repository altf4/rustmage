pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Blocking,
        }),
        &[Instruction::grow(Subject::Targets, 3, 1)],
    ),
    ..CardRules::EMPTY
};
