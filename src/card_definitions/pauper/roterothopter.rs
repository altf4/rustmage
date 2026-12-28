pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 1, 0)],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    extras: &CardExtras {
        activation_turn_limits: &[(0, 2)],

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
