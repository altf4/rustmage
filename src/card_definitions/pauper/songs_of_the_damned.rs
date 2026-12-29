pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddManaScaled {
            color: ChoiceColor::Black,
            amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(1))),
        }],
    ),
    ..CardRules::EMPTY
};
