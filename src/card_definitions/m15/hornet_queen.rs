pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(19450),
        4,
    )])],
    ..CardRules::EMPTY
};
