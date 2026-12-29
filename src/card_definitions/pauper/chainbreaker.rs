pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    enters: Counters {
        minus_one: 2,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 3,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::RemoveCountersOfKind {
            subject: Subject::Targets,
            kind: CounterKind::MinusOne,
            amount: AmountValue::Fixed(1),
        }],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
