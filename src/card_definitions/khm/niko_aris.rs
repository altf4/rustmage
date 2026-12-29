pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(5676),
                amount: AmountValue::ChosenX,
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
        },
    ],
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::CANT_BE_BLOCKED,
                },
                Instruction::DelayTargetEvent {
                    event: DelayedTargetEvent::DealsDamage,
                    ability: 1,
                },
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
                loyalty: Some(-1),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: 1,
                tapped: true,
                ..ObjectTarget::ANY
            })),
            program: &[Instruction::Damage(AmountValue::Multiple {
                value: &AmountValue::Stat(StatValue::CardsDrawnThisTurn),
                factor: 2,
            })],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5676), 1)],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
    ],
    ..CardRules::EMPTY
};
