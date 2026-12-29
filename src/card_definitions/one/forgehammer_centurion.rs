pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                relation: CastRelation::You,
                subject: DepartureSubject::Other,
                ..DepartureRule::DIES
            }),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Oil,
                1,
            )],
        ),
        TriggeredAbility::attacks(&[
            Instruction::MayPaySourceCounters {
                kind: CounterKind::Oil,
                amount: 2,
                skip: 1,
            },
            Instruction::Reflexive { ability: 2 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::prevent_blocking(Subject::Targets)],
        },
    ],
    ..CardRules::EMPTY
};
