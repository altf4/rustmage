pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::GainLife(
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
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card::from_catalogue_id(5462), 1)],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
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
        ),
    ],
    ..CardRules::EMPTY
};
