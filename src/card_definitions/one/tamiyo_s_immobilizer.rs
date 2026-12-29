pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            remove: Some((Some(CounterKind::Oil), 1)),
            ..ActivationCost::ZERO
        },
        targets: one(object(1 | 16)),
        program: &[Instruction::Tap(Subject::Targets)],
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 4)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
