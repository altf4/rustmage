pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyNonlandsAtMostManaValue(AmountValue::Fixed(2)),
            Instruction::add_mana(
                ManaUnit::Split(ChoiceColor::Black, ChoiceColor::Green),
                AmountValue::MovedCount,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
