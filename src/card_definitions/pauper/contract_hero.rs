pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card(5302),
                amount: 1,
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayCosts {
                    costs: &[
                        ResolutionCost {
                            objects: Some(ResolutionObjectCost {
                                cost: AdditionalCost {
                                    kind: EffectChoiceKind::Sacrifice,
                                    filter: SacrificeFilter {
                                        keywords: Keywords::NONE,
                                        source_only: false,
                                        kinds: 16,
                                        nonland: false,
                                        other: false,
                                        tokens: None,
                                        artifact_enchantment_or_token: false,
                                        subtype: None,
                                    },
                                },
                                count: 1,
                            }),
                            ..ResolutionCost::FREE
                        },
                        ResolutionCost {
                            objects: Some(ResolutionObjectCost {
                                cost: AdditionalCost {
                                    kind: EffectChoiceKind::Discard,
                                    filter: SacrificeFilter {
                                        keywords: Keywords::NONE,
                                        source_only: false,
                                        kinds: 0,
                                        nonland: false,
                                        other: false,
                                        tokens: None,
                                        artifact_enchantment_or_token: false,
                                        subtype: None,
                                    },
                                },
                                count: 1,
                            }),
                            ..ResolutionCost::FREE
                        },
                    ],
                    skip: 1,
                },
                Instruction::Grow {
                    subject: Subject::Source,
                    power: 2,
                    toughness: 0,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
