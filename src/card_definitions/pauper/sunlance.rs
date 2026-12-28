pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::WithoutColors(1),
        }),
        &[Instruction::damage(3)],
    ),
    ..CardRules::EMPTY
};
