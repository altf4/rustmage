// Complete pinned Oracle and XMage behavior, with actual card-specific outcome proof.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green])),
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(3),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(PERMANENT_KINDS),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomAny,
            },
        ))],
    )],
    ..CardRules::EMPTY
};
