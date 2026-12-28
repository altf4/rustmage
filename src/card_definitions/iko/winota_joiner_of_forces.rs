pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Human",
            exclude: true,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CaptureEntryResult,
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::AllOf(&[
                        LibrarySelectionFilter::Kinds(1),
                        LibrarySelectionFilter::Subtype("Human"),
                    ]),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(6),
                destination: LibraryPickDestination::BattlefieldTappedAttacking,
                public: false,
                maximum_mana_value: None,
            }),
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::INDESTRUCTIBLE,
                permanent: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
