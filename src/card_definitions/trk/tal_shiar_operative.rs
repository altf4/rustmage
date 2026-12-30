// Oracle and pinned XMage reviewed. Modal choice and its target are bound at trigger resolution.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[Instruction::modal(&[
        SpellMode {
            text: "Target creature you control gains deathtouch until end of turn.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::DEATHTOUCH,
            }],
        },
        SpellMode::untargeted("Surveil 1.", &[Instruction::surveil(1)]),
    ])])],
    ..CardRules::EMPTY
};
