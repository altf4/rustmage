pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE_OR_PLANESWALKER,
            predicate: &TargetPredicate::Colors(colors::WHITE | colors::GREEN),
        }),
        &[Instruction::DESTROY, Instruction::gain_life(1)],
    ),
    ..CardRules::EMPTY
};
