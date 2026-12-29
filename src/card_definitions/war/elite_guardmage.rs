pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::gain_life(3),
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};
