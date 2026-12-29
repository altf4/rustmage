pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::grow(Subject::Source, 1, 1),
        Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::TRAMPLE,
        },
    ])],
    activated: &[ActivatedAbility::crew::<2>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
