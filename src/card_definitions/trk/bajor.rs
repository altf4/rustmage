// Pinned Oracle and XMage: tapped Planet, entry life, red or white mana.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(1)])],
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::WHITE | colors::RED },
    >()],
    ..CardRules::EMPTY
};
