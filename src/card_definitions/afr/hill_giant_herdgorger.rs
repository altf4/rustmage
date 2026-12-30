pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(3)])],

    ..CardRules::EMPTY
};
