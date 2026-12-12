pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        establishes_day_as_enters: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPay {
                cost: ManaCost {
                    generic: 1,
                    colored: [0, 0, 0, 0, 0, 0],
                },
                subject: CounterSubject::Related,
                exile: false,
                unpaid_skip: 0,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DayNightChanged,
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 4,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::AllOf(&[
                        LibrarySelectionFilter::Kinds(1),
                        LibrarySelectionFilter::ManaValueAtMost(3),
                    ]),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomAny,
                },
                look: LibraryLook::Fixed(4),
                destination: LibraryPickDestination::Hand,
                public: false,
                maximum_mana_value: None,
            })],
        },
    ],
    ..CardRules::EMPTY
};
