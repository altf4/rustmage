pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Draw three",
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(3)],
        },
        SpellMode {
            text: "Return creatures",
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
