const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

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
    triggers: &[TriggeredAbility::enters(&[
        Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(2),
        },
    ])],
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
