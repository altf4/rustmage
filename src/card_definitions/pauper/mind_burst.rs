pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::Discard(
            PlayerSet::Targeted,
            AmountValue::Sum(&[
                AmountValue::Fixed(1),
                AmountValue::Stat(StatValue::NamedCount {
                    filter: CountFilter::graveyard(CastRelation::Any, 0),
                    name: "Mind Burst",
                }),
            ]),
        )],
    ),
    ..CardRules::EMPTY
};
