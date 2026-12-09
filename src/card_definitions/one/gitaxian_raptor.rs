pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            remove: Some((Some(CounterKind::Oil), 1)),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            power: 1,
            toughness: -1,
        }],
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
