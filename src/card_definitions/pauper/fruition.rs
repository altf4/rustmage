pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Forest"),
                ..CountFilter::battlefield(CastRelation::Any, LAND_KIND)
            })),
        )],
    ),
    ..CardRules::EMPTY
};
