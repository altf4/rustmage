pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Make a Retreat",
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Stand and Fight",
            targets: one(TargetRule::Creature),
            program: &[Instruction::grow(Subject::Targets, 1, 3)],
        },
    ]),

    ..CardRules::EMPTY
};
