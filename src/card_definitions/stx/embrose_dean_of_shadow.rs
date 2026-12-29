pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::OTHER_CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::damage(2),
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            counters: DepartureCounters::Kind(CounterKind::PlusOne),
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
