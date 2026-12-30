// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessAtLeastTwo,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersUntapped,
        &[Instruction::modal(&[
            SpellMode {
                text: "Target creature gains flying until end of turn.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FLYING,
                }],
            },
            SpellMode::untargeted("Surveil 1.", &[Instruction::surveil(1)]),
        ])],
    )],
    activated: &[ActivatedAbility::TAP_BLUE],
    ..CardRules::EMPTY
};
