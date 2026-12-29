pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::add_mana(
            ManaUnit::Colored(ChoiceColor::Black),
            AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                CREATURE_KIND,
            ))),
        )],
    ),
    ..CardRules::EMPTY
};
