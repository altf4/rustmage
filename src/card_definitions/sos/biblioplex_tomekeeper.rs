// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::optional_modes(&[
        SpellMode::no_modes("Choose no mode."),
        SpellMode {
            text: "Target creature becomes prepared.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Prepare {
                subject: Subject::Targets,
            }],
        },
        SpellMode {
            text: "Target creature becomes unprepared.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Unprepare {
                subject: Subject::Targets,
            }],
        },
    ])])],
    ..CardRules::EMPTY
};
