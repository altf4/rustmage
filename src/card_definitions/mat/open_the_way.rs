pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::All,
                filter: LibrarySelectionFilter::Kinds(2),
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::UntilCount {
                kinds: 2,
                amount: AmountValue::ChosenX,
            },
            destination: LibraryPickDestination::BattlefieldTapped,
            public: true,
            maximum_mana_value: None,
        })],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        cast_x_at_most_players: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
