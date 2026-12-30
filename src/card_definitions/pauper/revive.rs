pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::Colors(colors::GREEN),
        }),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};
