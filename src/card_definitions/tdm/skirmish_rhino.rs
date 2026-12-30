pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::lose_and_gain_life(2),
    ])],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
