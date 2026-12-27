// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: (1 << 2) | (1 << 3),
                amount: 1,
            })],
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                colored: [0, 0, 4, 0, 0, 0],
                generic: 0,
                mana_component: true,
                tap: true,
                sacrifice: true,
                alternatives: &[
                    ManaCost {
                        colored: [0, 0, 3, 1, 0, 0],
                        generic: 0,
                    },
                    ManaCost {
                        colored: [0, 0, 2, 2, 0, 0],
                        generic: 0,
                    },
                    ManaCost {
                        colored: [0, 0, 1, 3, 0, 0],
                        generic: 0,
                    },
                    ManaCost {
                        colored: [0, 0, 0, 4, 0, 0],
                        generic: 0,
                    },
                ],
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 2)],
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
