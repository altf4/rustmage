pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::WithoutColors(4),
            },
            predicate: &TargetPredicate::EnteredBattlefieldThisTurn,
        }),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
