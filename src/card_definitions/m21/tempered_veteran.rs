const ACTIVATE: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: one(TargetRule::Creature),
    program: &[Instruction::PutCounters {
        subject: Subject::Targets,
        kind: CounterKind::PlusOne,
        amount: 1,
    }],
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 0, 0],
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::HasCounter(CounterKind::PlusOne),
            }),
            ..ACTIVATE
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                colored: [2, 0, 0, 0, 0, 0],
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ACTIVATE
        },
    ],
    ..CardRules::EMPTY
};
