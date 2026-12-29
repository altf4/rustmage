pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::TAP_GREEN],
    ..CardRules::EMPTY
};
