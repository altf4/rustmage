// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 5 damage to a creature or planeswalker",
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::damage(5)],
        },
        SpellMode {
            text: "Destroy an artifact",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
