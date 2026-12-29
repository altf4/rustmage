pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Midnight Charm deals 1 damage to target creature and you gain 1 life.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(1), Instruction::gain_life(1)],
        },
        SpellMode {
            text: "Target creature gains first strike until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            }],
        },
        SpellMode {
            text: "Tap target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
    ]),
    ..CardRules::EMPTY
};
