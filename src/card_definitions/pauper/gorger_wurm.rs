pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    extras: &CardExtras {
        devour: Some(DevourSpec {
            kinds: 1,
            counters_per_permanent: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
