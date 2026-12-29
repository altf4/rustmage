pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost::ZERO,
            targets: TargetPlan::NONE,
            program: &[Instruction::Untap(Subject::Source)],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        },
    ],
    extras: &CardExtras {
        activation_put_counters: &[(1, CounterKind::MinusOne, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
