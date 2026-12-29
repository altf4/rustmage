pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::Tap(Subject::Targets)],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],

    ..CardRules::EMPTY
};
