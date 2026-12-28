pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 4,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Permanent,
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::Graveyard,
                },
                look: LibraryLook::Fixed(4),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            }),
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(13274),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
