pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::BlinkCrewContributorsUntilEndStep,
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO,
        &[Instruction::Crew { minimum: 1 }],
    )],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 6,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
