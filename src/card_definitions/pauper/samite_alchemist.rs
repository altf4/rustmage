pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            generic: 0,
            colored: [2, 0, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(4),
            },
            Instruction::Tap(Subject::Targets),
            Instruction::PreventUntapInYourNextStep(Subject::Targets),
        ],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
