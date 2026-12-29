pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::Damage(AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Cleric"),
                ..CountFilter::battlefield(CastRelation::Any, 0)
            }))),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Cleric"),
                    ..CountFilter::battlefield(CastRelation::Any, 0)
                })),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
