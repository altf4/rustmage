pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::PowerAtLeast(4),
        }),
        &[Instruction::Destroy, Instruction::gain_life(3)],
    ),
    ..CardRules::EMPTY
};
