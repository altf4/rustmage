pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::CastPayment(EntryPaymentCount::IfFewerColors {
                minimum: 2,
                counters: 2,
            }),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
