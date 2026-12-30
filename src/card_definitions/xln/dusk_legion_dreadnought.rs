pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::VIGILANCE,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 6,
        }),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::crew::<2>()],
    ..CardRules::EMPTY
};
