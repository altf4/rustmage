pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Midnight Charm deals 1 damage to target creature and you gain 1 life.",
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::Damage(1),
                Instruction::GainLife(PlayerSet::Controller, 1),
            ],
        },
        SpellMode {
            text: "Target creature gains first strike until end of turn.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            }],
        },
        SpellMode {
            text: "Tap target creature.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::Tap],
        },
    ]),
    ..CardRules::EMPTY
};
