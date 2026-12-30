pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::exactly(2, TargetRule::Any),
        &[Instruction::DamageAllTargetsScaled(AmountValue::Fixed(2))],
    ),
    ..CardRules::EMPTY
};
