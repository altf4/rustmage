pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::Count(CountFilter::controlled(16)),
            minimum: 3,
        },
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(object(19)),
        program: &[Instruction::Tap(Subject::Targets)],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
