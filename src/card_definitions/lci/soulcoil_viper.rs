pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[Instruction::return_targets(
            ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
        )],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
