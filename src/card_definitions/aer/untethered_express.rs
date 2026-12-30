pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 4,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::attacks(&[Instruction::put_counters(
        Subject::Source,
        CounterKind::PlusOne,
        1,
    )])],
    activated: &[ActivatedAbility::crew::<1>()],
    ..CardRules::EMPTY
};
