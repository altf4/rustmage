pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::REACH.union(Keywords::MENACE),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::OpponentLostLife,
            amount: EntryCounterAmount::Fixed(1),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
