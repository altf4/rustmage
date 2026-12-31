pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        x_symbols: 2,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::PlusOne),
        }],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subject: DepartureSubject::SelfOnly,
            ..DepartureRule::DIES
        },
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5266),
            amount: AmountValue::DepartureCounterCount(CounterKind::PlusOne),
            tapped: false,
        }],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(1)),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
