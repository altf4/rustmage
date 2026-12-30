pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE_OR_PLANESWALKER,
            predicate: &TargetPredicate::Colors(colors::BLUE | colors::GREEN),
        }),
        &[Instruction::EXILE, Instruction::surveil(1)],
    ),
    ..CardRules::EMPTY
};
