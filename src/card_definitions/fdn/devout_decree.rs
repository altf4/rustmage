pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE_OR_PLANESWALKER,
            predicate: &TargetPredicate::Colors(colors::BLACK | colors::RED),
        }),
        &[Instruction::EXILE, Instruction::scry(1)],
    ),
    ..CardRules::EMPTY
};
