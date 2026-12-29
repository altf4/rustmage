pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::GainLife(
            PlayerSet::Targeted,
            AmountValue::Sum(&[
                AmountValue::Stat(StatValue::Count(CountFilter::battlefield(
                    CastRelation::Any,
                    1,
                ))),
                AmountValue::Stat(StatValue::Count(CountFilter::battlefield(
                    CastRelation::Any,
                    1,
                ))),
            ]),
        )],
    ),
    ..CardRules::EMPTY
};
