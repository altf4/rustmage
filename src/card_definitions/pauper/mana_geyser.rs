pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::add_mana(
            ManaUnit::Colored(ChoiceColor::Red),
            AmountValue::Stat(StatValue::TappedCount(CountFilter::battlefield(
                CastRelation::Opponent,
                LAND_KIND,
            ))),
        )],
    ),
    ..CardRules::EMPTY
};
