pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    activated: &[ActivatedAbility::crew::<1>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
