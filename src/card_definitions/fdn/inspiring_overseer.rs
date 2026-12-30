pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::gain_life(1),
        Instruction::draw(1),
    ])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
