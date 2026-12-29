pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::Colors(16),
        }),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};
