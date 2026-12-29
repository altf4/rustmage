const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::VIGILANCE,
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::Not(&StatValue::SourceNoncreature), 1),
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..ACTIVATION
        },
        ActivatedAbility {
            program: &[Instruction::Crew { minimum: 1 }],
            ..ACTIVATION
        },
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
