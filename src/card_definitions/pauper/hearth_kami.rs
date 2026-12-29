pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        cost: ActivationCost {
            sacrifice: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::ManaValueExactly {
            base: &TargetRule::ARTIFACT,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        program: &[Instruction::ActivationX, Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
