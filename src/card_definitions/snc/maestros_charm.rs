pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Look at the top five cards",
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 5,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::Graveyard,
                },
                look: LibraryLook::Fixed(5),
                destination: LibraryPickDestination::Hand,
                public: false,
                maximum_mana_value: None,
            })],
        },
        SpellMode {
            text: "Each opponent loses 3 life and you gain 3 life",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::Opponent, 3),
                Instruction::GainLife(PlayerSet::Controller, 3),
            ],
        },
        SpellMode {
            text: "Deal 5 damage to a creature or planeswalker",
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 64,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::Damage(5)],
        },
    ]),
    ..CardRules::EMPTY
};
