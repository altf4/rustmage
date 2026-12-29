pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::draw(1),
        Instruction::lose_life(1),
    ])],
    ..CardRules::EMPTY
};
