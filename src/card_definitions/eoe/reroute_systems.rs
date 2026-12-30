pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target artifact or creature gains indestructible until end of turn.",
            targets: one(TargetRule::ARTIFACT_OR_CREATURE),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
        },
        SpellMode {
            text: "Reroute Systems deals 2 damage to target tapped creature.",
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                tapped: true,
                ..ObjectTarget::ANY
            })),
            program: &[Instruction::damage(2)],
        },
    ]),
    ..CardRules::EMPTY
};
