const GRAVE_SIZE: StatExpr = StatExpr {
    value: StatValue::Count(CountFilter {
        zone: CountZone::Graveyard,
        relation: 0,
        kind: 0,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: true,
    }),
    multiplier: 1,
    offset: 0,
};
const SIZE: DynamicStats = DynamicStats {
    power: Some(GRAVE_SIZE),
    toughness: Some(GRAVE_SIZE),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, SIZE)],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(SIZE),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost {
                            kind: EffectChoiceKind::Sacrifice,
                            filter: SacrificeFilter {
                                kinds: 1,
                                other: true,
                                keywords: Keywords::NONE,
                                nonland: false,
                                source_only: false,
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
            Instruction::Skip(1),
            Instruction::TapSource,
        ],
    }],
    ..CardRules::EMPTY
};
