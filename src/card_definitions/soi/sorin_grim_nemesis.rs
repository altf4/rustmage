pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::RevealTopToHandLoseManaValue(
                PlayerSet::Opponent,
            )],
        ),
        ActivatedAbility::loyalty(
            0,
            one(TargetRule::CREATURE_OR_PLANESWALKER),
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::damage_amount(AmountValue::ChosenX),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::ChosenX),
            ],
        ),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::NONE,
            &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(18254),
                amount: AmountValue::Stat(StatValue::HighestLifeTotal),
                tapped: false,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
