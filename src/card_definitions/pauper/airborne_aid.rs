pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Bird"),
                ..CountFilter::battlefield(CastRelation::Any, 0)
            })),
        )],
    ),
    ..CardRules::EMPTY
};
