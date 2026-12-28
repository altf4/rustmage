pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayCosts {
                    costs: &[
                        ResolutionCost {
                            objects: Some(ResolutionObjectCost {
                                cost: AdditionalCost::sacrifice(SacrificeFilter {
                                    subtype: Some("Food"),
                                    ..SacrificeFilter::ANY
                                }),
                                count: 1,
                            }),
                            ..ResolutionCost::FREE
                        },
                        ResolutionCost {
                            mana: ManaCost {
                                generic: 2,
                                colored: [1, 0, 0, 0, 0, 0],
                            },
                            ..ResolutionCost::FREE
                        },
                    ],
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::Tap],
        },
    ],
    ..CardRules::EMPTY
};
