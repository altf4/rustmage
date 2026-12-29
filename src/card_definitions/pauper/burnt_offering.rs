pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::add_mana(
            ManaUnit::Split(ChoiceColor::Black, ChoiceColor::Red),
            AmountValue::SacrificeCostManaValueWithBonus(0),
        )],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
