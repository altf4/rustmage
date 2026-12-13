pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyNonlandsAtMostManaValue(AmountValue::Fixed(2)),
            Instruction::AddManaSplitScaled {
                first: ChoiceColor::Black,
                second: ChoiceColor::Green,
                amount: AmountValue::MovedCount,
            },
        ],
    ),
    ..CardRules::EMPTY
};
