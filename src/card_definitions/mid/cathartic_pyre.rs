pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 3 damage to target creature or planeswalker.",
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::damage(3)],
        },
        SpellMode {
            text: "Discard up to two cards, then draw that many cards.",
            targets: TargetPlan::NONE,
            program: &[Instruction::discard_up_to_draw(2)],
        },
    ]),
    ..CardRules::EMPTY
};
