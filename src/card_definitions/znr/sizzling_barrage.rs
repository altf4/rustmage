pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::BlockedThisTurn,
        }),
        &[Instruction::Damage(4)],
    ),
    ..CardRules::EMPTY
};
