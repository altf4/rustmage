pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 5,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(2),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::Graveyard,
                },
                look: LibraryLook::Fixed(5),
                destination: LibraryPickDestination::Battlefield,
                public: true,
                maximum_mana_value: None,
            })],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::OtherThanPhysicalSource,
            }),
            program: &[
                Instruction::MayExileDepartedSource { skip: 2 },
                Instruction::ExileDepartedSourceRememberOrSkip(1),
                Instruction::PutOwnGraveyardTargetsOnTop,
            ],
        },
    ],
    ..CardRules::EMPTY
};
