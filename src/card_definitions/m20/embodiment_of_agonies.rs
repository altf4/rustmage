pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::Stat(StatValue::DistinctOwnGraveyardNonlandManaCosts),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
