pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                counters: DepartureCounters::Kind(CounterKind::MinusOne),
                ..DepartureRule::CREATURE_DIES
            }),
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::dies(&[Instruction::ScheduleNextEndStepWithDeathCards { ability: 2 }]),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::ReturnDelayedGraveyardObjectsToHand],
        ),
    ],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Black, ChoiceColor::Red],
        )),
        one(TargetRule::OTHER_CREATURE),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::MinusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
