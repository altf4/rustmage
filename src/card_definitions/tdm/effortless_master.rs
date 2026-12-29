pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::at_least(StatValue::SpellsCastThisTurn, 2),
            amount: EntryCounterAmount::Fixed(2),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
