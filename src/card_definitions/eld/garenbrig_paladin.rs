pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::CastPayment(EntryPaymentCount::AtLeastOfColor {
                color: Some(ChoiceColor::Green),
                minimum: 3,
                counters: 1,
            }),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
