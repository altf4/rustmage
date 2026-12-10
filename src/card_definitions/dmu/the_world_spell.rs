const LOOK: &[Instruction] = &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
    spec: LibrarySelectionSpec {
        look: 7,
        count: LibrarySelectionCount::Fixed(1),
        filter: LibrarySelectionFilter::AllOf(&[
            LibrarySelectionFilter::Kinds(1 | 2 | 16 | 32 | 64 | 256),
            LibrarySelectionFilter::NonSubtype("Saga"),
        ]),
        optional: true,
        reveal: true,
        remainder: LibraryRemainder::BottomRandom,
    },
    look: LibraryLook::Fixed(7),
    destination: LibraryPickDestination::Hand,
    public: false,
    maximum_mana_value: None,
})];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: LOOK,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: LOOK,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::DeployFilteredHandPermanents {
                maximum: 2,
                filter: SearchFilter::NonSubtype("Saga"),
            }],
        },
    ],
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
