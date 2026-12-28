pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::When {
                event: &TriggerCondition::SelfBlocksOrBecomesBlockedByCreatureWithKeyword(
                    Keywords::FLYING,
                ),
                guard: StepGuard::Expression {
                    value: StatValue::SourceAttacking,
                    minimum: None,
                    maximum: Some(0),
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleStep {
                step: TriggerStep::EndCombat,
                relation: CastRelation::Any,
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
    ],
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
