pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddManaScaled {
            color: ChoiceColor::Red,
            amount: AmountValue::Stat(StatValue::TappedCount(CountFilter::battlefield(
                CastRelation::Opponent,
                2,
            ))),
        }],
    ),
    ..CardRules::EMPTY
};
