pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Damaged,
        }),
        &[Instruction::Destroy, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
