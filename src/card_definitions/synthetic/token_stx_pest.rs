pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::gain_life(1)])],
    ..CardRules::EMPTY
};
