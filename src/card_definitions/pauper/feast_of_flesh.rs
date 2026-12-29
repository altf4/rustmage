pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage_amount(AmountValue::Sum(&[
                AmountValue::Fixed(1),
                AmountValue::Stat(StatValue::NamedCount {
                    filter: CountFilter::graveyard(CastRelation::Any, 0),
                    name: "Feast of Flesh",
                }),
            ])),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Sum(&[
                    AmountValue::Fixed(1),
                    AmountValue::Stat(StatValue::NamedCount {
                        filter: CountFilter::graveyard(CastRelation::Any, 0),
                        name: "Feast of Flesh",
                    }),
                ]),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
