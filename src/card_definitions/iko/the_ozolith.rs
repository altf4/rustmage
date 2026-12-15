pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: 1,
                relation: CastRelation::You,
                counters: DepartureCounters::Any,
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::PutEventCounters {
                subject: Subject::Source,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::SourceHasCounters,
            },
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::May { skip: 1 },
                Instruction::MoveAllCountersFromSource,
            ],
        },
    ],
    ..CardRules::EMPTY
};
