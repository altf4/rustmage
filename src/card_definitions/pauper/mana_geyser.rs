pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddManaScaled {
            color: ChoiceColor::Red,
            amount: AmountValue::Stat(StatValue::TappedCount(CountFilter::battlefield(
                CastRelation::Opponent,
                LAND_KIND,
            ))),
        }],
    ),
    ..CardRules::EMPTY
};
