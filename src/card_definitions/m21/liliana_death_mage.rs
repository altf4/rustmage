pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::RETURN_TO_HAND],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::CREATURE),
            &[
                Instruction::DESTROY,
                Instruction::LoseLifeTargetController(2),
            ],
        ),
        ActivatedAbility::loyalty(
            -7,
            one(TargetRule::OPPONENT),
            &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Multiple {
                    value: &AmountValue::Stat(StatValue::Count(CountFilter::graveyard(
                        CastRelation::Opponent,
                        CREATURE_KIND,
                    ))),
                    factor: 2,
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
