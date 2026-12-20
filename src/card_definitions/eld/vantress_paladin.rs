pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::CastPayment(EntryPaymentCount::AtLeastOfColor {
                color: Some(ChoiceColor::Blue),
                minimum: 3,
                counters: 1,
            }),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
