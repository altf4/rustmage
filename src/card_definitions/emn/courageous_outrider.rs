// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Subtype("Human"),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomAny,
            },
        ),
    )])],
    ..CardRules::EMPTY
};
