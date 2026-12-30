// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Create a Citizen token",
            &[Instruction::create_tokens(Card::from_catalogue_id(7240), 1)],
        ),
        SpellMode::untargeted(
            "Create a Treasure token",
            &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        ),
    ])])],
    ..CardRules::EMPTY
};
