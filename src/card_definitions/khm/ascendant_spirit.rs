pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        snow: true,
        activation_snow_costs: &[(0, 2), (1, 3), (2, 4)],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::SetCreatureTypes {
                    subject: Subject::Source,
                    types: &["Spirit", "Warrior"],
                },
                Instruction::SetBaseStatsPermanent {
                    subject: Subject::Source,
                    power: Some(2),
                    toughness: Some(3),
                },
            ],
        },
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
            cost: ActivationCost {
                generic: 3,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfSourceCreatureSubtype {
                    subtype: "Warrior",
                    skip: 3,
                },
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::Flying,
                    amount: 1,
                },
                Instruction::SetCreatureTypes {
                    subject: Subject::Source,
                    types: &["Spirit", "Warrior", "Angel"],
                },
                Instruction::SetBaseStatsPermanent {
                    subject: Subject::Source,
                    power: Some(4),
                    toughness: Some(4),
                },
            ],
        },
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
            cost: ActivationCost {
                generic: 4,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfSourceCreatureSubtype {
                    subtype: "Angel",
                    skip: 2,
                },
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: 2,
                },
                Instruction::GrantSourcePermanentTrigger(0),
            ],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
