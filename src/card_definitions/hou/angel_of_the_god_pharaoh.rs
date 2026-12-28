pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: true,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
