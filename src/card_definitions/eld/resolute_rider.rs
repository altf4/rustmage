const LIFELINK: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        colored: [0, 0, 2, 0, 0, 0],
        alternatives: &[
            ManaCost {
                colored: [1, 0, 1, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [2, 0, 0, 0, 0, 0],
                generic: 0,
            },
        ],
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::GrantKeywords {
        subject: Subject::Source,
        keywords: Keywords::LIFELINK,
    }],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [1, 0, 3, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [2, 0, 2, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [3, 0, 1, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [4, 0, 0, 0, 0, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    activated: &[
        LIFELINK,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 3, 0, 0, 0],
                alternatives: &[
                    ManaCost {
                        colored: [1, 0, 2, 0, 0, 0],
                        generic: 0,
                    },
                    ManaCost {
                        colored: [2, 0, 1, 0, 0, 0],
                        generic: 0,
                    },
                    ManaCost {
                        colored: [3, 0, 0, 0, 0, 0],
                        generic: 0,
                    },
                ],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
            ..LIFELINK
        },
    ],
    ..CardRules::EMPTY
};
