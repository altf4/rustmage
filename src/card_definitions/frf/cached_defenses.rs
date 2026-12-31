pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Bolster(AmountValue::Fixed(3))],
    ),
    ..CardRules::EMPTY
};
