const TAP_CREATURE: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    cycling: false,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost {
        colored: [1, 0, 0, 0, 0, 0],
        generic: 3,
        tap: true,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: one(TargetRule::CREATURE),
    program: &[Instruction::Tap(Subject::Targets)],
    sorcery: false,
    once_per_turn: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        TAP_CREATURE,
        ActivatedAbility {
            guard: ActivationGuard::StatAtLeast {
                value: StatValue::OpponentPoisonCounters,
                minimum: 3,
            },
            cost: ActivationCost {
                generic: 0,
                ..TAP_CREATURE.cost
            },
            ..TAP_CREATURE
        },
    ],
    ..CardRules::EMPTY
};
