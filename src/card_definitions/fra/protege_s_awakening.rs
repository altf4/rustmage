// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::EnsureJaceToken,
            Instruction::EmpowerJace(AmountValue::Fixed(6)),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
