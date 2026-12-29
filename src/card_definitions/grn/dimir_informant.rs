pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::surveil(2)])],

    ..CardRules::EMPTY
};
