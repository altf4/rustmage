const REVEAL_EIGHT: LibrarySelectionEffect = LibrarySelectionEffect {
    spec: LibrarySelectionSpec {
        count: LibrarySelectionCount::Fixed(1),
        filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
        optional: true,
        reveal: true,
        remainder: LibraryRemainder::Graveyard,
    },
    look: LibraryLook::Fixed(8),
    destination: LibraryPickDestination::Battlefield,
    public: true,
    maximum_mana_value: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::ControlledCreaturePowerAtLeast {
                        minimum: 4,
                        other: false,
                    },
                    1,
                ),
                skip: 2,
            },
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(2),
                    ..REVEAL_EIGHT.spec
                },
                ..REVEAL_EIGHT
            }),
            Instruction::Skip(1),
            Instruction::SelectLibrary(REVEAL_EIGHT),
        ],
    ),
    ..CardRules::EMPTY
};
