// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    deck_limit: None,
    triggers: &[TriggeredAbility::dies(&[Instruction::sacrifice(
        PlayerSet::Opponent,
        SacrificeFilter::ARTIFACT_OR_CREATURE,
        1,
    )])],
    ..CardRules::EMPTY
};
