const SENTINELS: StatValue = StatValue::NamedCount {
    filter: CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 1,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: false,
    },
    name: "The Hollow Sentinel",
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Proliferated(CastRelation::You),
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "If you don't control a creature named The Hollow Sentinel, create The Hollow Sentinel.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::If {
                        guard: StepGuard::Expression {
                            value: SENTINELS,
                            minimum: None,
                            maximum: Some(0),
                        },
                        skip: 1,
                    },
                    Instruction::CreateTokens {
                        token: Card(6683),
                        amount: 1,
                        tapped: false,
                    },
                ],
            },
            SpellMode {
                text: "Target artifact creature you control gains flying and lifelink until end of turn.",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::creature_you_control(),
                    predicate: &TargetPredicate::Kinds(16),
                }),
                program: &[Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
                }],
            },
        ])],
    }],
    extras: &CardExtras {
        toxic: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
