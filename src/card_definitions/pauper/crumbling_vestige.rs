pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::enters(&[Instruction::AddMana(
        ManaProduction::any_color(1),
    )])],
    activated: &[ActivatedAbility::TAP_COLORLESS],
    ..CardRules::EMPTY
};
