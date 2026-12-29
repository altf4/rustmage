// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::YOURS
            })),
            program: &[Instruction::Untap(Subject::Targets)],
            sorcery: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                tap: true,
                generic: 3,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::WaterbendCost(3),
                Instruction::Tap(Subject::Targets),
            ],
            sorcery: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
