const SENTINELS: StatValue = StatValue::NamedCount {
    filter: CountFilter::controlled(CREATURE_KIND),
    name: "The Hollow Sentinel",
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Proliferated(CastRelation::You),
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "If you don't control a creature named The Hollow Sentinel, create The Hollow Sentinel.",
                &[
                    Instruction::If {
                        guard: StepGuard::at_most(SENTINELS, 0),
                        skip: 1,
                    },
                    Instruction::create_tokens(Card(6683), 1),
                ],
            ),
            SpellMode {
                text: "Target artifact creature you control gains flying and lifelink until end of turn.",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::YOUR_CREATURE,
                    predicate: &TargetPredicate::Kinds(ARTIFACT_KIND),
                }),
                program: &[Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
                }],
            },
        ])],
    )],
    extras: &CardExtras {
        toxic: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
