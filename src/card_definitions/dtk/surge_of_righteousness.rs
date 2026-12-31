pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Colors(colors::BLACK | colors::RED),
            },
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[Instruction::DESTROY, Instruction::gain_life(2)],
    ),
    ..CardRules::EMPTY
};
