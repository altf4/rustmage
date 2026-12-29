pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                mana_component: true,
                generic: 3,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::surveil(1)],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
    ],

    ..CardRules::EMPTY
};
