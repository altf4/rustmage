pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Thunder — {0} — Thunder Magic deals 2 damage to target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(2)],
        },
        SpellMode {
            text: "Thundara — {3} — Thunder Magic deals 4 damage to target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(4)],
        },
        SpellMode {
            text: "Thundaga — {5}{R} — Thunder Magic deals 8 damage to target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(8)],
        },
    ]),
    mode_costs: Some(&[
        ManaCost::ZERO,
        generic(3),
        ManaCost::with_symbols(5, &[ChoiceColor::Red]),
    ]),
    ..CardRules::EMPTY
};
