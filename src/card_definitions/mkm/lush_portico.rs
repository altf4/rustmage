pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::enters(&[Instruction::surveil(1)])],
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
