pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5302), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayCosts {
                    costs: &[
                        ResolutionCost {
                            objects: Some(ResolutionObjectCost {
                                cost: AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT),
                                count: 1,
                            }),
                            ..ResolutionCost::FREE
                        },
                        ResolutionCost {
                            objects: Some(ResolutionObjectCost {
                                cost: AdditionalCost::DISCARD,
                                count: 1,
                            }),
                            ..ResolutionCost::FREE
                        },
                    ],
                    skip: 1,
                },
                Instruction::grow(Subject::Source, 2, 0),
            ],
        },
    ],
    ..CardRules::EMPTY
};
