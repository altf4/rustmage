// Pinned Oracle and XMage: tapped Planet, entry life, white or black mana.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(1)])],
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::WHITE | colors::BLACK },
    >()],
    ..CardRules::EMPTY
};
