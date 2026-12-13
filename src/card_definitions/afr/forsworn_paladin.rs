pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::MENACE,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                generic: 1,
                colored: [0, 0, 1, 0, 0, 0],
                mana_component: true,
                tap: true,
                life: 1,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5302),
                amount: 1,
                tapped: false,
            }],
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 1, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::Grow {
                    subject: Subject::Targets,
                    power: 2,
                    toughness: 0,
                },
                Instruction::IfActivationManaSpent {
                    condition: ActivationManaCondition::Treasure,
                    skip: 1,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::DEATHTOUCH,
                },
            ],
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],

    ..CardRules::EMPTY
};
