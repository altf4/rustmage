pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::White, 1),
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpells),
        })]),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::White]))
                .with_self_sacrifice(),
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(6),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::AnyOf(&[
                        LibrarySelectionFilter::Subtype("Bat"),
                        LibrarySelectionFilter::Subtype("Bird"),
                        LibrarySelectionFilter::Subtype("Mouse"),
                        LibrarySelectionFilter::Subtype("Rabbit"),
                    ]),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
