pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokensScaled {
            token: Card::from_catalogue_id(8111),
            amount: AmountValue::Divided {
                value: &AmountValue::Sum(&[
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        zone: CountZone::Graveyard,
                        relation: 0,
                        kind: 1,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: true,
                    })),
                    AmountValue::Fixed(1),
                ]),
                divisor: std::num::NonZeroU16::new(2).unwrap(),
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
