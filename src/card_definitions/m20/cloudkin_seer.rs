pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    ..CardRules::EMPTY
};
