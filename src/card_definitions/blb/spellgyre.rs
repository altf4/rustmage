pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target spell.",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::Counter],
        },
        SpellMode::untargeted(
            "Surveil 2, then draw two cards.",
            &[Instruction::surveil(2), Instruction::draw(2)],
        ),
    ]),
    ..CardRules::EMPTY
};
