// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 3,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::to_battlefield(SearchFilter::BasicLand, 2, true),
    )])],
    ..CardRules::EMPTY
};
