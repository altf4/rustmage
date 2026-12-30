pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(4)),
            Instruction::GainLife(
                PlayerSet::Targeted,
                AmountValue::Sum(&[
                    AmountValue::Stat(StatValue::NamedCount {
                        filter: CountFilter::graveyard(CastRelation::Any, 0),
                        name: "Life Burst",
                    }),
                    AmountValue::Stat(StatValue::NamedCount {
                        filter: CountFilter::graveyard(CastRelation::Any, 0),
                        name: "Life Burst",
                    }),
                    AmountValue::Stat(StatValue::NamedCount {
                        filter: CountFilter::graveyard(CastRelation::Any, 0),
                        name: "Life Burst",
                    }),
                    AmountValue::Stat(StatValue::NamedCount {
                        filter: CountFilter::graveyard(CastRelation::Any, 0),
                        name: "Life Burst",
                    }),
                ]),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
