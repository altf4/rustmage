const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 0, 0, 0, 1,
    ]))],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Legendary,
            }),
            program: &[
                Instruction::AddCreatureTypes {
                    subject: Subject::Targets,
                    types: &["God"],
                },
                Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
            ],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Subtype("God"),
            }),
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Indestructible,
                amount: 1,
            }],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
