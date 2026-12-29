pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutControlledPermanentCounterBatch(&[(
            ControlledPermanentFilter {
                all_kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..ControlledPermanentFilter::ANY
            },
            CounterKind::PlusOne,
            1,
        )])],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
