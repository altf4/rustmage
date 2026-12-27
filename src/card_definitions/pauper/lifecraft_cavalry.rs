pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::PermanentLeftBattlefieldThisTurn,
            amount: EntryCounterAmount::Fixed(2),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
