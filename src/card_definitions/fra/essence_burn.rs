pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE_OR_PLANESWALKER,
            predicate: &TargetPredicate::Colors(colors::BLACK | colors::GREEN),
        }),
        &[Instruction::damage(5), Instruction::ExileIfDiesThisTurn],
    ),
    ..CardRules::EMPTY
};
