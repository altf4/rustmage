pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ActivationX,
                Instruction::CreateSizedToken {
                    token: Card::from_catalogue_id(6971),
                    size: AmountValue::ChosenX,
                },
            ],
            sorcery: true,
            once_per_turn: false,
        },
        ActivatedAbility::unearth(ManaCost {
            generic: 2,
            colored: [0, 0, 0, 0, 1, 0],
        }),
    ],
    ..CardRules::EMPTY
};
