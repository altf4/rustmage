pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 0, 1, 0,
        ]))],
        once_per_turn: true,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    extras: &CardExtras {
        activation_put_counters: &[(0, CounterKind::ZeroMinusOne, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
