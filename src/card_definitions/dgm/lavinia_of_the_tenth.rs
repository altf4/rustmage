pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::PROTECTION_RED,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::DetainOpposingNonlands {
            maximum_mana_value: 4,
        },
    ])],
    ..CardRules::EMPTY
};
