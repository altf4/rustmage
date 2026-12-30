pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(1),
        Instruction::discard(1),
    ])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
