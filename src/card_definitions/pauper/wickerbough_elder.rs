pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    enters: Counters {
        minus_one: 1,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 1, 0],
            mana_component: true,
            remove: Some((Some(CounterKind::MinusOne), 1)),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        program: &[Instruction::DESTROY],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
