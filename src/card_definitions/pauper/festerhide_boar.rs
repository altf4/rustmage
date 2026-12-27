pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::CreatureDied,
            amount: EntryCounterAmount::Fixed(2),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
