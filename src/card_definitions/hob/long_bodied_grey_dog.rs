pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::create_tapped_tokens(Card(5302), 1),
    ])],
    keywords: Keywords::REACH.union(Keywords::FLASH),
    ..CardRules::EMPTY
};
