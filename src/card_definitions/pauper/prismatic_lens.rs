pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 0, 1,
            ]))],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
    ],
    ..CardRules::EMPTY
};
