pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5302),
        1,
    )])],
    ..CardRules::EMPTY
};
