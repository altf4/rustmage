pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::modal(&[
            SpellMode {
                text: "Target creature gets +1/+0 and gains deathtouch until end of turn.",
                targets: one(TargetRule::CREATURE),
                program: &[
                    Instruction::grow(Subject::Targets, 1, 0),
                    Instruction::GrantKeywords {
                        subject: Subject::Targets,
                        keywords: Keywords::DEATHTOUCH,
                    },
                ],
            },
            SpellMode::untargeted(
                "Each opponent loses 1 life and you gain 1 life.",
                &[Instruction::lose_and_gain_life(1)],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
