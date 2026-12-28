// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                colored: [0, 0, 1, 0, 0, 0],
                generic: 3,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::Discard(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
        },
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                colored: [0, 0, 0, 1, 0, 0],
                generic: 0,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: true,
                },
                object(PLANESWALKER_KIND as u8),
            ])),
            program: &[Instruction::damage(1)],
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
