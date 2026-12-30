pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::BlockedThisTurn,
        }),
        &[Instruction::damage(4)],
    ),
    ..CardRules::EMPTY
};
