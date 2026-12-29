pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Create a 1/1 colorless Robot artifact creature token.",
            &[Instruction::create_tokens(Card(5277), 1)],
        ),
        SpellMode {
            text: "Target creature gets +3/+0 and gains first strike until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 3, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FIRST_STRIKE,
                },
            ],
        },
    ]),
    ..CardRules::EMPTY
};
