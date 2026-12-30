pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted("Do Homework — Draw three cards.", &[Instruction::draw(3)]),
        SpellMode {
            text: "Fight Crime — Counter target spell. Draw a card.",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::Counter, Instruction::draw(1)],
        },
    ]),
    ..CardRules::EMPTY
};
