pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Fight the Current",
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Find a Crossing",
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 1, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::CANT_BE_BLOCKED,
                },
            ],
        },
    ]),

    ..CardRules::EMPTY
};
