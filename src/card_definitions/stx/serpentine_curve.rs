pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card::from_catalogue_id(5347),
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Sum(&[
                    AmountValue::Fixed(1),
                    AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(12))),
                    AmountValue::Stat(StatValue::Count(CountFilter::exile(CastRelation::You, 12))),
                ]),
            },
        ],
    ),
    ..CardRules::EMPTY
};
