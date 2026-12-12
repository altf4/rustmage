pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GainLife(PlayerSet::Controller, 2),
                Instruction::SelectLibraryTo(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        look: 3,
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Any,
                        optional: false,
                        reveal: false,
                        remainder: LibraryRemainder::BottomAny,
                    },
                    look: LibraryLook::Fixed(3),
                    destination: LibraryPickDestination::ExileFaceDownRemember {
                        counter: Some(CounterKind::Hatching),
                    },
                    public: false,
                    maximum_mana_value: None,
                }),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GainLife(PlayerSet::Controller, 2),
                Instruction::SelectLibraryTo(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        look: 3,
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Any,
                        optional: false,
                        reveal: false,
                        remainder: LibraryRemainder::BottomAny,
                    },
                    look: LibraryLook::Fixed(3),
                    destination: LibraryPickDestination::ExileFaceDownRemember {
                        counter: Some(CounterKind::Hatching),
                    },
                    public: false,
                    maximum_mana_value: None,
                }),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: false,
            }],
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
