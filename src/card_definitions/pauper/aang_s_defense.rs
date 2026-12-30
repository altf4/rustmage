pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::Blocking,
        }),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
