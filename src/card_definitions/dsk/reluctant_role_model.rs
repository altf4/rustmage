pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SURVIVAL,
            &[Instruction::ChooseSourceCounterKind(&[
                CounterKind::Flying,
                CounterKind::Lifelink,
                CounterKind::PlusOne,
            ])],
        ),
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                counters: DepartureCounters::Any,
                ..DepartureRule::SELF_OR_YOUR_CREATURE_DIES
            }),
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::PutSavedCounters {
                from: TriggerObject::Event,
                subject: Subject::Targets,
            }],
        },
    ],
    ..CardRules::EMPTY
};
