pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::tap(&[
        Instruction::SelectLibraryToHandRememberCount(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(1),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::Keep,
            },
        )),
    ])],
    ..CardRules::EMPTY
};
