pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gains indestructible until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
        },
        SpellMode {
            text: "Destroy target creature with toughness 4 or greater.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::ToughnessAtLeast(4),
            }),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
