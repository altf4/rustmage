pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::DiscardRandom(PlayerSet::Targeted, 1)],
        once_per_turn: false,
        sorcery: true,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
