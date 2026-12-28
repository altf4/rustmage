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
                                cost: AdditionalCost {
                                    kind: EffectChoiceKind::Sacrifice,
                                    filter: SacrificeFilter {
                                        keywords: Keywords::NONE,
                                        source_only: false,
                                        kinds: 0,
                                        nonland: false,
                                        other: false,
                                        tokens: None,
                                        artifact_enchantment_or_token: false,
                                        subtype: Some("Food"),
                                    },
                                },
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
