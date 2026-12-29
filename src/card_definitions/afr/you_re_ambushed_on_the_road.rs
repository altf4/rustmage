pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Make a Retreat",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Stand and Fight",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 1, 3)],
        },
    ]),

    ..CardRules::EMPTY
};
