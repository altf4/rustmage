pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::FlipTwoCoinsGrantSourceKeywords {
            both_heads: Keywords::DOUBLE_STRIKE,
            both_tails: Keywords::MENACE,
        },
    ])],
    ..CardRules::EMPTY
};
