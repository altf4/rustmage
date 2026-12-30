pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5296),
        1,
    )])],
    activated: &[ActivatedAbility::crew::<2>()],
    keywords: Keywords::REACH,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
