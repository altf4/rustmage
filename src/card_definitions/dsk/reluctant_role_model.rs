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
                subject: DepartureSubject::SelfOrOtherMatching,
                counters: DepartureCounters::Any,
                ..DepartureRule::YOUR_CREATURE_DIES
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
