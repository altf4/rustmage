pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::on_departure(
            DepartureRule {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..DepartureRule::YOUR_OTHER_PERMANENT_DIES
            },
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
