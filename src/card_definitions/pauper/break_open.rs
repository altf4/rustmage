pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::FaceDown,
        }),
        &[Instruction::TurnTargetFaceUp],
    ),
    ..CardRules::EMPTY
};
