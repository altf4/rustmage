const PLUS_ONE: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(1),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[
        Instruction::Draw(PlayerSet::Controller, 1),
        Instruction::Discard(PlayerSet::Controller, 1),
    ],
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    sorcery: true,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        PLUS_ONE,
        ActivatedAbility {
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::Grow {
                    subject: Subject::Targets,
                    power: 2,
                    toughness: 0,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE),
                },
            ],
            ..PLUS_ONE
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-8),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::DrawRemembered(AmountValue::Fixed(4)),
                // The reflexive trigger requires at least four actual draws.
                Instruction::IfRememberedDrawsBelow {
                    minimum: 4,
                    skip: 1,
                },
                Instruction::Reflexive { ability: 0 },
            ],
            ..PLUS_ONE
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::Any),
        program: &[Instruction::DamageScaled(AmountValue::Stat(
            StatValue::ControllerHandSize,
        ))],
    }],
    ..CardRules::EMPTY
};
