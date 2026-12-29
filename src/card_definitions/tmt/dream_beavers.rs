pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::lose_and_gain_life(1),
        Instruction::scry(1),
    ])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
