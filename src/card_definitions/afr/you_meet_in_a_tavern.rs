pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Form a Party",
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(5),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(5),
                    filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
            ))],
        ),
        SpellMode::untargeted(
            "Start a Brawl",
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                2,
                2,
            )],
        ),
    ]),

    ..CardRules::EMPTY
};
