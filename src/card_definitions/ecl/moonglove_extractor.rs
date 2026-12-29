pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::draw(1),
        Instruction::lose_life(1),
    ])],
    ..CardRules::EMPTY
};
