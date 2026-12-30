pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::dies(&[Instruction::draw(1)])],
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};
