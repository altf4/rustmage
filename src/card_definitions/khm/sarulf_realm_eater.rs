pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: u16::MAX,
                relation: CastRelation::Opponent,
                ..DepartureRule::DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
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
