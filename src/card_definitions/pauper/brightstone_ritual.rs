pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::add_mana(
            ManaUnit::Colored(ChoiceColor::Red),
            AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Goblin"),
                ..CountFilter::battlefield(CastRelation::Any, 0)
            })),
        )],
    ),
    ..CardRules::EMPTY
};
