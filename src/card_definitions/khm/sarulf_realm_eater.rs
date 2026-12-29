pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: u16::MAX,
                relation: CastRelation::Opponent,
                ..DepartureRule::DIES
            }),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::SourceCounters(CounterKind::PlusOne), 1),
                event: &TriggerCondition::YOUR_UPKEEP,
            },
            &[
                Instruction::MayRemoveSourceCounter {
                    kind: CounterKind::PlusOne,
                    skip: 1,
                },
                Instruction::RemoveAllSourceCountersExileOtherNonlands(CounterKind::PlusOne),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
