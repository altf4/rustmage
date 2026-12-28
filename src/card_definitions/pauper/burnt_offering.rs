pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddManaSplitScaled {
            first: ChoiceColor::Black,
            second: ChoiceColor::Red,
            amount: AmountValue::SacrificeCostManaValueWithBonus(0),
        }],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
