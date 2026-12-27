const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: (1 << 1) | (1 << 3),
                amount: 1,
            })],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 4, 0, 0, 0, 0],
                mana_component: true,
                tap: true,
                sacrifice: true,
                alternatives: &[
                    ManaCost {
                        colored: [0, 3, 0, 1, 0, 0],
                        generic: 0,
                    },
                    ManaCost {
                        colored: [0, 2, 0, 2, 0, 0],
                        generic: 0,
                    },
                    ManaCost {
                        colored: [0, 1, 0, 3, 0, 0],
                        generic: 0,
                    },
                    ManaCost {
                        colored: [0, 0, 0, 4, 0, 0],
                        generic: 0,
                    },
                ],
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 2)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
