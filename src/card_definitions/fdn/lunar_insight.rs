// Directly authored from complete Oracle and pinned XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::DistinctManaValues(CountFilter {
                exclude: LAND_KIND,
                ..CountFilter::controlled(0)
            })),
        )],
    ),
    ..CardRules::EMPTY
};
