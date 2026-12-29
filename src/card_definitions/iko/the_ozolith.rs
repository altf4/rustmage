pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: CREATURE_KIND,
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
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::SourceHasCounters,
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            },
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::may(1), Instruction::MoveAllCountersFromSource],
        },
    ],
    ..CardRules::EMPTY
};
