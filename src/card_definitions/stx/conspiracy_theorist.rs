pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayCosts {
                    costs: &[ResolutionCost {
                        mana: ManaCost {
                            generic: 1,
                            colored: [0; 6],
                        },
                        objects: Some(ResolutionObjectCost {
                            cost: AdditionalCost {
                                kind: EffectChoiceKind::Discard,
                                filter: SacrificeFilter {
                                    kinds: 0,
                                    keywords: Keywords::NONE,
                                    source_only: false,
                                    nonland: false,
                                    other: false,
                                    tokens: None,
                                    subtype: None,
                                    artifact_enchantment_or_token: false,
                                },
                            },
                            count: 1,
                        }),
                        ..ResolutionCost::FREE
                    }],
                    skip: 1,
                },
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::DiscardedOneOrMoreExcludingKinds {
                relation: CastRelation::You,
                excluded: 2,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileDiscardBatchForCast,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
                amount: 1,
                optional_skip: Some(0),
            }],
        },
    ],
    ..CardRules::EMPTY
};
