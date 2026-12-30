pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(3),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(INSTANT_OR_SORCERY),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomAny,
            },
        ),
    )])],
    ..CardRules::EMPTY
};
