pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::BattlefieldDeparture(
            DepartureRule {
                subject: DepartureSubject::SelfOnly,
                destinations: &[crate::engine::Zone::Graveyard, crate::engine::Zone::Exile],
                ..DepartureRule::ANY
            },
        )),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ReturnEventCardToHand,
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5342),
                amount: 1,
                tapped: false,
            },
        ],
    }],
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Filtered {
                    base: &TargetRule::Creature,
                    predicate: &TargetPredicate::Nontoken,
                },
                min: 0,
                max: 1,
            }),
            program: &[
                Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::Ghostform,
                    amount: 1,
                },
                Instruction::GrantTargetPermanentTrigger(0),
            ],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::Exile],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(9305))],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
    ],
    ..CardRules::EMPTY
};
