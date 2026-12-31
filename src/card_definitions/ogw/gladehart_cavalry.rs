pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(6, TargetRule::OTHER_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility::on_departure(
            DepartureRule {
                counters: DepartureCounters::Kind(CounterKind::PlusOne),
                ..DepartureRule::YOUR_CREATURE_DIES
            },
            &[Instruction::gain_life(2)],
        ),
    ],
    ..CardRules::EMPTY
};
