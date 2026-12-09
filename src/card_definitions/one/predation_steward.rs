pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 2,
            mana_component: true,
            tap: true,
            remove: Some((Some(CounterKind::Oil), 1)),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Creature),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            power: 2,
            toughness: 2,
        }],
        sorcery: true,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Oil, 2)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
