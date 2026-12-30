pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(StatValue::SourceCounters(CounterKind::Arrowhead), 0),
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::SacrificeSource],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::Arrowhead), 1)),
            ..ActivationCost::TAP
        },
        one(TargetRule::CREATURE),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::MinusOne,
            1,
        )],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Arrowhead, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
