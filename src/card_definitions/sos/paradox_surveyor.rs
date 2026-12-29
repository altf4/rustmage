// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(5),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Kinds(LAND_KIND),
                    LibrarySelectionFilter::HasX,
                ]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ),
    )])],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(
            0,
            &[ChoiceColor::Blue, ChoiceColor::Blue, ChoiceColor::Green],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
