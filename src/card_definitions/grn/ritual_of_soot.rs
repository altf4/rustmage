pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyManaValue {
            kinds: 1,
            maximum: AmountValue::Fixed(3),
        }],
    ),
    ..CardRules::EMPTY
};
