const TRAMPLE: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: Some("Skeleton"),
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    source_only: false,
    own_turn: false,
    keywords: Keywords::TRAMPLE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::CreatureDied,
                skip: 2,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(8684),
                amount: 2,
                tapped: true,
            },
            Instruction::Skip(1),
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(8684),
                amount: 1,
                tapped: true,
            },
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(0, TRAMPLE),
            StaticAbilityFragment::ControlledSubtypeAttacksEachCombat("Skeleton"),
            StaticAbilityFragment::CreatureGroupScaling {
                filters: &[CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: Some("Skeleton"),
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                }],
                value: StatValue::Sum(&[
                    StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 1,
                        exclude: 0,
                        subtype: Some("Skeleton"),
                        basic: false,
                        other: false,
                        cards_only: false,
                    }),
                    StatValue::Fixed(-1),
                ]),
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
        ],
    }],
    extras: &CardExtras {
        keyword_grants: &[TRAMPLE],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
