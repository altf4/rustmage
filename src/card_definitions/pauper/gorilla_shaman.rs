pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::ManaValueExactly {
            base: &TargetRule::Filtered {
                base: &object(16),
                predicate: &TargetPredicate::WithoutKinds(1),
            },
            amount: AmountValue::ChosenX,
            value: None,
        }),
        program: &[
            Instruction::ActivationXWithMinimum {
                symbols: 2,
                minimum: 0,
            },
            Instruction::Destroy,
        ],
    }],
    ..CardRules::EMPTY
};
