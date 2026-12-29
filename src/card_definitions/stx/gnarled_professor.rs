pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::Learn])],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
