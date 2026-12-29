pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::in_your_graveyard(1 | 2 | 16 | 32 | 64 | 256)),
            8,
        ),
        cycling: false,
        origin: ActivationOrigin::Graveyard,
        cost: ActivationCost {
            colored: [0, 1, 1, 0, 0, 0],
            generic: 4,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSource(
            ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
        )],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
