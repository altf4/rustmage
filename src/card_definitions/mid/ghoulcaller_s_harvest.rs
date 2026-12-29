pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(8111),
            amount: AmountValue::Divided {
                value: &AmountValue::Sum(&[
                    AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                        CREATURE_KIND,
                    ))),
                    AmountValue::Fixed(1),
                ]),
                divisor: printed_nonzero!(2),
            },
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 3,
            colored: [0, 0, 1, 0, 1, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
