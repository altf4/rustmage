pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::lose_and_gain_life(3),
    ])],
    ..CardRules::EMPTY
};
