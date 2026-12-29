// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
        ),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilKinds(CREATURE_KIND),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            })],
        ),
        ActivatedAbility::loyalty(
            -11,
            one(TargetRule::CREATURE),
            &[
                Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Stat(StatValue::ControllerLife),
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
