pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::TAP_COLORLESS],
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(1)])],
    ..CardRules::EMPTY
};
