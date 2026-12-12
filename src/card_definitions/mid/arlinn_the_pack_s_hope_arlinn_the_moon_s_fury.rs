pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: true,
            exhaust: false,
            cycling: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreatureFlashAndEntryCounterUntilNextTurn],
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: true,
            exhaust: false,
            cycling: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5412),
                amount: 2,
                tapped: false,
            }],
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
