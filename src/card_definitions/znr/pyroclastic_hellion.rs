pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayCosts {
                    costs: &[ResolutionCost {
                        objects: Some(ResolutionObjectCost {
                            cost: AdditionalCost {
                                kind: EffectChoiceKind::ReturnToHand,
                                filter: SacrificeFilter {
                                    kinds: 2,
                                    keywords: Keywords::NONE,
                                    other: false,
                                    source_only: false,
                                    nonland: false,
                                    tokens: None,
                                    artifact_enchantment_or_token: false,
                                    subtype: None,
                                },
                            },
                            count: 1,
                        }),
                        ..ResolutionCost::FREE
                    }],
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::DamagePlayers(PlayerSet::Opponent, 2)],
        },
    ],
    ..CardRules::EMPTY
};
