pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                optional: false,
                reveal: true,
                remainder: LibraryRemainder::Graveyard,
            },
            look: LibraryLook::Fixed(5),
            destination: LibraryPickDestination::Battlefield,
            public: true,
            maximum_mana_value: None,
        })]),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::other_in_your_graveyard(0)),
            program: &[
                Instruction::MayExileDepartedSource { skip: 2 },
                Instruction::ExileGraveyardArrival {
                    from: TriggerObject::Source,
                    result: ArrivalExile::RememberOrSkip(1),
                },
                Instruction::PutOwnGraveyardTargetsOnTop,
            ],
        },
    ],
    ..CardRules::EMPTY
};
