pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(2)])],
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
