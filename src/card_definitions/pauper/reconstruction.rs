pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(16)),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};
