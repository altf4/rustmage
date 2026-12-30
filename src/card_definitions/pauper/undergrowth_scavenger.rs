pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::Stat(StatValue::Count(CountFilter::graveyard(
                CastRelation::Any,
                CREATURE_KIND,
            ))),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
