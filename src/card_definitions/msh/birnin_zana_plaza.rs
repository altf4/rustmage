pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(1)])],
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::WHITE | colors::GREEN },
    >()],
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
