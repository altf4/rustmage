pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::GainLife(
            PlayerSet::Targeted,
            AmountValue::Sum(&[
                AmountValue::Stat(StatValue::Count(CountFilter::battlefield(
                    CastRelation::Any,
                    CREATURE_KIND,
                ))),
                AmountValue::Stat(StatValue::Count(CountFilter::battlefield(
                    CastRelation::Any,
                    CREATURE_KIND,
                ))),
            ]),
        )],
    ),
    ..CardRules::EMPTY
};
