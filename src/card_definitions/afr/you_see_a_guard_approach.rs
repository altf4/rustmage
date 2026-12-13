pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Distract the Guard",
            targets: one(TargetRule::Creature),
            program: &[Instruction::Tap],
        },
        SpellMode {
            text: "Hide",
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF,
            }],
        },
    ]),

    ..CardRules::EMPTY
};
