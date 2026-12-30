pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Fight the Current",
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Find a Crossing",
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 1, 0),
                Instruction::cannot_be_blocked(Subject::Targets),
            ],
        },
    ]),

    ..CardRules::EMPTY
};
