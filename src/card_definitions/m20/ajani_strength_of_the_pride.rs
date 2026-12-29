const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),

            program: &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Sum(&[
                    AmountValue::Stat(StatValue::CountAllKinds(CountFilter::controlled(
                        CREATURE_KIND,
                    ))),
                    AmountValue::Stat(StatValue::CountAllKinds(CountFilter::controlled(
                        PLANESWALKER_KIND,
                    ))),
                ]),
            )],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),

            program: &[Instruction::create_tokens(Card::from_catalogue_id(5462), 1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(0),

            program: &[
                Instruction::If {
                    guard: StepGuard::at_least(
                        StatValue::ControllerLifeAboveStarting { minimum: 15 },
                        1,
                    ),
                    skip: 1,
                },
                Instruction::ExileSourceAndBattlefieldGroup(&[BattlefieldFilter {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    ..BattlefieldFilter::OPPONENTS
                }]),
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
