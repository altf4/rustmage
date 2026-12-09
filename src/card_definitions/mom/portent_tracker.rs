// Directly authored from the pinned Oracle and XMage implementation.
const TAP: ActivationCost = ActivationCost {
    tap: true,
    ..ActivationCost::ZERO
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: TAP,
            targets: one(object(2)),
            program: &[Instruction::Untap],
            sorcery: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: TAP,
            targets: one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Kinds(256),
            }),
            program: &[
                Instruction::IfLiveTarget {
                    predicate: LiveTargetPredicate::BattleProtectedByOpponent,
                    skip: 2,
                },
                Instruction::RemoveCounter {
                    subject: Subject::Targets,
                    kind: CounterKind::Defense,
                },
                Instruction::Skip(1),
                Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::Defense,
                    amount: 1,
                },
            ],
            sorcery: true,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
