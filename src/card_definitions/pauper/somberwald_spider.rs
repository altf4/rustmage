pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::REACH,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::CreatureDied,
            amount: EntryCounterAmount::Fixed(2),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
