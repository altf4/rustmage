pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(1),
        Instruction::discard(1),
    ])],
    ..CardRules::EMPTY
};
