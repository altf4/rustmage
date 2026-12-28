pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[
            Instruction::damage(3),
            Instruction::EnsureJaceToken,
            Instruction::EmpowerJace(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
