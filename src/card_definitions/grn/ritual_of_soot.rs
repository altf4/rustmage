pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyManaValue {
            kinds: CREATURE_KIND,
            maximum: AmountValue::Fixed(3),
        }],
    ),
    ..CardRules::EMPTY
};
