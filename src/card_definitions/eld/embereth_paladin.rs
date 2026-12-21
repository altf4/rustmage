pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::CastPayment(EntryPaymentCount::AtLeastOfColor {
                color: Some(ChoiceColor::Red),
                minimum: 3,
                counters: 1,
            }),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
