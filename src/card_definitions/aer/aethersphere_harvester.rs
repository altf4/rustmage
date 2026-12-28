const ACTIVATION: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(2),
        }],
    }],
    activated: &[
        ActivatedAbility {
            program: &[
                Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                    kind: PlayerCounterKind::Energy,
                    amount: 1,
                }),
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::LIFELINK,
                },
            ],
            ..ACTIVATION
        },
        ActivatedAbility {
            program: &[Instruction::Crew { minimum: 1 }],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
