pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PermanentToGraveyard {
                kinds: u16::MAX,
                relation: CastRelation::Opponent,
                exclude_source_kinds: 0,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: StatValue::SourceCounters(CounterKind::PlusOne),
                    minimum: Some(1),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayRemoveSourceCounter {
                    kind: CounterKind::PlusOne,
                    skip: 1,
                },
                Instruction::RemoveAllSourceCountersExileOtherNonlands(CounterKind::PlusOne),
            ],
        },
    ],
    ..CardRules::EMPTY
};
