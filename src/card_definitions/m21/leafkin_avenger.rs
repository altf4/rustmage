pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
                colors: 1 << 4,
                amount: &StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
            })],
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 0, 1, 0, 0],
                generic: 7,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: false,
                },
                object(64),
            ])),
            program: &[Instruction::DamageScaled(AmountValue::SourcePower)],
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
