pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        x_symbols: 1,
        uncounterable: true,
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter::CREATURE],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            source: EntryCopySource::BattlefieldWithXCounters(CounterKind::PlusOne),
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
