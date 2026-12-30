// Pinned Oracle and XMage: tapped Planet, entry life, blue or red mana.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(1)])],
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::RED },
    >()],
    ..CardRules::EMPTY
};
