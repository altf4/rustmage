pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutColors(colors::WHITE),
        }),
        &[Instruction::damage(3)],
    ),
    ..CardRules::EMPTY
};
