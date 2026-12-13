pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card::from_catalogue_id(5347),
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
            Instruction::PutRememberedPermanentCountersScaled {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Sum(&[
                    AmountValue::Fixed(1),
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        zone: CountZone::Graveyard,
                        relation: 0,
                        kind: 12,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: true,
                    })),
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        zone: CountZone::Exile,
                        relation: 0,
                        kind: 12,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: true,
                    })),
                ]),
            },
        ],
    ),
    ..CardRules::EMPTY
};
