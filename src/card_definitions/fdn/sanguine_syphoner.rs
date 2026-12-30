pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::lose_and_gain_life(1),
    ])],
    ..CardRules::EMPTY
};
