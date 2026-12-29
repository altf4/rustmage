pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::White,
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::White,
                    ChoiceColor::White,
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::White,
                    ChoiceColor::White,
                    ChoiceColor::White,
                    ChoiceColor::Blue,
                ],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 4]),
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(ARTIFACT_KIND | ENCHANTMENT_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ),
    )])],
    ..CardRules::EMPTY
};
