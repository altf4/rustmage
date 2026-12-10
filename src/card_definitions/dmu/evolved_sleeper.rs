pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 1, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::SetCreatureTypes {
                    subject: Subject::Source,
                    types: &["Human", "Cleric"],
                },
                Instruction::SetBaseStatsPermanent {
                    subject: Subject::Source,
                    power: Some(2),
                    toughness: Some(2),
                },
            ],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 1, 0, 0, 0],
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfSourceCreatureSubtype {
                    subtype: "Cleric",
                    skip: 3,
                },
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::Deathtouch,
                    amount: 1,
                },
                Instruction::SetCreatureTypes {
                    subject: Subject::Source,
                    types: &["Phyrexian", "Human", "Cleric"],
                },
                Instruction::SetBaseStatsPermanent {
                    subject: Subject::Source,
                    power: Some(3),
                    toughness: Some(3),
                },
            ],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 2, 0, 0, 0],
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfSourceCreatureSubtype {
                    subtype: "Phyrexian",
                    skip: 3,
                },
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
                Instruction::Draw(PlayerSet::Controller, 1),
                Instruction::LoseLife(PlayerSet::Controller, 1),
            ],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
        },
    ],
    ..CardRules::EMPTY
};
