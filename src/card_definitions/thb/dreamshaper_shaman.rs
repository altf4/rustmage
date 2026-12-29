pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    mana: ManaCost::with_symbols(2, &[ChoiceColor::Red]),
                    objects: Some(ResolutionObjectCost {
                        count: 1,
                        cost: AdditionalCost::sacrifice(SacrificeFilter {
                            nonland: true,
                            ..SacrificeFilter::ANY
                        }),
                    }),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::NonlandPermanent,
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilMatch(LibrarySelectionFilter::NonlandPermanent),
                destination: LibraryPickDestination::Battlefield,
                public: true,
                maximum_mana_value: None,
            }),
        ],
    )],
    ..CardRules::EMPTY
};
