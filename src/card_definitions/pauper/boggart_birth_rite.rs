pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::Subtype("Goblin"),
        }),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};
