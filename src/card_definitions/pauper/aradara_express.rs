pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::crew::<4>()],
    keywords: Keywords::MENACE,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 8,
            toughness: 6,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
