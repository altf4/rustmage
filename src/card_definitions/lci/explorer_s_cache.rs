pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            counters: DepartureCounters::Kind(CounterKind::PlusOne),
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[Instruction::MoveCountersFromSource {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
            }],
        )
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::PlusOne, 2)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
