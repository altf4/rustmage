pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: true,
                tap: false,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            sorcery: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility::unearth(ManaCost {
            generic: 0,
            colored: [0, 1, 0, 0, 0, 0],
        }),
    ],
    ..CardRules::EMPTY
};
