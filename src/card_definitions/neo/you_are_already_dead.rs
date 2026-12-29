pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Damaged,
        }),
        &[Instruction::DESTROY, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
