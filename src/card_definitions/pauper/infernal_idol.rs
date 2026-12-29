pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                generic: 1,
                colored: [0, 0, 2, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(2), Instruction::lose_life(2)],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
