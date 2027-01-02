pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::Stat(StatValue::LifeGainedThisTurn),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
