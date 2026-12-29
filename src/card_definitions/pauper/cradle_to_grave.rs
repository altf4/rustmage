pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::WithoutColors(colors::BLACK),
            },
            predicate: &TargetPredicate::EnteredBattlefieldThisTurn,
        }),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};
