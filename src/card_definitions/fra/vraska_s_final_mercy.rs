// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "You lose 2 life. Destroy target creature or planeswalker.",
            targets: one(object(1 | PLANESWALKER_KIND)),
            program: &[Instruction::lose_life(2), Instruction::Destroy],
        },
        SpellMode {
            text: "You lose 2 life. Empower Jace 6.",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::lose_life(2),
                Instruction::EnsureJaceToken,
                Instruction::EmpowerJace(AmountValue::Fixed(6)),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
