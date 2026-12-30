pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::VIGILANCE,
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::Not(&StatValue::SourceNoncreature), 1),
            ..ActivatedAbility::TAP_ANY_COLOR
        },
        ActivatedAbility::untargeted(ActivationCost::ZERO, &[Instruction::Crew { minimum: 1 }]),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
