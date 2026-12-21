pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCostsFor {
                players: PlayerSet::Controller,
                costs: &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost {
                            kind: EffectChoiceKind::FilteredCost {
                                action: CostAction::TapPermanents(1),
                                any: &[CostMatch::WithoutSubtype("Human")],
                            },
                            filter: SacrificeFilter {
                                kinds: 1,
                                keywords: Keywords::NONE,
                                nonland: false,
                                source_only: false,
                                other: false,
                                subtype: None,
                                tokens: None,
                                artifact_enchantment_or_token: false,
                            },
                        },
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                skip: 2,
            },
            Instruction::Grow {
                subject: Subject::Source,
                power: 1,
                toughness: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::TRAMPLE,
            },
        ],
    }],
    ..CardRules::EMPTY
};
