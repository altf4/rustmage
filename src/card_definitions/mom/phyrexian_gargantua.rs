pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(2),
        Instruction::lose_life(2),
    ])],
    ..CardRules::EMPTY
};
