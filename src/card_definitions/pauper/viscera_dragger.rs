pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            guard: ActivationGuard::Always,
            cycling: true,
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: true,
                discard: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
        },
        ActivatedAbility::unearth(ManaCost {
            generic: 1,
            colored: [0, 0, 1, 0, 0, 0],
        }),
    ],
    ..CardRules::EMPTY
};
