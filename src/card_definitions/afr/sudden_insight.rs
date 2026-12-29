pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::DistinctManaValues(CountFilter {
                exclude: 2,
                ..CountFilter::in_your_graveyard(0)
            })),
        )],
    ),

    ..CardRules::EMPTY
};
