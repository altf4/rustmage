pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            generic: 1,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            remove: Some((Some(CounterKind::Charge), 1)),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(object(16)),
        program: &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::Charge,
            amount: 1,
        }],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Charge, 6)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
