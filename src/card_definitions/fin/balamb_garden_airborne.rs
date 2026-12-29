pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::attacks(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::crew::<1>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
