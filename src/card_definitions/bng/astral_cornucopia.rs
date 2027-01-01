pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        x_symbols: 3,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::Charge),
        }],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ChoiceStat {
            colors: colors::ALL,
            amount: &StatValue::SourceCounters(CounterKind::Charge),
        },
    )])],
    ..CardRules::EMPTY
};
