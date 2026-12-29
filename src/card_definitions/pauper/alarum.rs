pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Nonattacking,
        }),
        &[
            Instruction::Untap(Subject::Targets),
            Instruction::grow(Subject::Targets, 1, 3),
        ],
    ),
    ..CardRules::EMPTY
};
