pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                rule: TargetRule::Any,
                min: 0,
                max: 4,
            },
            TargetSpec {
                rule: object(0),
                min: 2,
                max: 2,
            },
        ]),
        &[
            Instruction::DamageDivided { total: 4 },
            Instruction::SelectGroup(1),
            Instruction::Tap,
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(8983),
                amount: 1,
                tapped: false,
            },
            Instruction::Draw(PlayerSet::Controller, 2),
        ],
    ),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 0, 2, 0, 0],
            mana_component: true,
            discard: true,
            alternatives: &[
                ManaCost {
                    generic: 0,
                    colored: [0, 1, 0, 1, 0, 0],
                },
                ManaCost {
                    generic: 0,
                    colored: [0, 2, 0, 0, 0, 0],
                },
            ],
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5302),
            amount: 1,
            tapped: false,
        }],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
