pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddManaScaled {
            color: ChoiceColor::Red,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Goblin"),
                ..CountFilter::battlefield(CastRelation::Any, 0)
            })),
        }],
    ),
    ..CardRules::EMPTY
};
