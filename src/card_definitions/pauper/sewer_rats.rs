pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),

    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            life: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            power: 1,
            toughness: 0,
        }],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    extras: &CardExtras {
        activation_turn_limits: &[(0, 3)],

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
