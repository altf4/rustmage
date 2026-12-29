pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Blue, ChoiceColor::Green],
        )),
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    )],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledCreatureCounterPlaced(CounterKind::PlusOne),
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Growth,
                amount: AmountValue::CounterPlacementAmount,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::SourceCounters(CounterKind::Growth), 20),
                event: &TriggerCondition::YOUR_UPKEEP,
            },
            &[Instruction::WinGame],
        ),
    ],
    ..CardRules::EMPTY
};
