pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 7,
            toughness: 11,
        }),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::crew::<6>()],
    ..CardRules::EMPTY
};
