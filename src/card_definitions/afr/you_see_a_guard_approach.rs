pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Distract the Guard",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
        SpellMode {
            text: "Hide",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF,
            }],
        },
    ]),

    ..CardRules::EMPTY
};
