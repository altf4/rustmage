// Direct typed behavior from full Oracle and complete pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(5, &[ChoiceColor::Red, ChoiceColor::Green]),
            ManaCost::with_symbols(5, &[ChoiceColor::Red; 2]),
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::attacks(&[Instruction::SelectLibrary(
        LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                optional: false,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::UntilKinds(CREATURE_KIND),
            destination: LibraryPickDestination::BattlefieldTappedAttacking,
            public: true,
            maximum_mana_value: None,
        },
    )])],
    ..CardRules::EMPTY
};
