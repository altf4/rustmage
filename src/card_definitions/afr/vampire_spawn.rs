pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::lose_and_gain_life(2),
    ])],
    ..CardRules::EMPTY
};
