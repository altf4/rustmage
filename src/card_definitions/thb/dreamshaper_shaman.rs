pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    mana: ManaCost {
                        generic: 2,
                        colored: [0, 0, 0, 1, 0, 0],
                    },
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
    }],
    ..CardRules::EMPTY
};
