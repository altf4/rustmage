pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                3,
            )],
        ),
        ActivatedAbility::loyalty(
            -1,
            TargetPlan::NONE,
            &[Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilMatch(LibrarySelectionFilter::Kinds(CREATURE_KIND)),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            })],
        ),
        ActivatedAbility::loyalty(
            -6,
            one(TargetRule::CREATURE),
            &[
                Instruction::grow(Subject::Targets, 10, 10),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
