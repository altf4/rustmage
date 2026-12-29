pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(1)])],
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLACK | colors::GREEN },
    >()],
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
