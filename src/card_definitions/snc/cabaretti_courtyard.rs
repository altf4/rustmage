pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SacrificeSourceReflexive { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Search(SearchSpec {
                    filter: SearchFilter::AllOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::AnyOf(&[
                            SearchFilter::Subtype("Mountain"),
                            SearchFilter::Subtype("Forest"),
                            SearchFilter::Subtype("Plains"),
                        ]),
                    ]),
                    maximum: 1,
                    destination: SearchDestination::Battlefield,
                    tapped: true,
                    reveal: false,
                }),
                Instruction::GainLife(PlayerSet::Controller, 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
