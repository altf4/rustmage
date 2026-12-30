pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLUE }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(4),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::ExcludingKinds(CREATURE_KIND | LAND_KIND),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomAny,
                },
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
