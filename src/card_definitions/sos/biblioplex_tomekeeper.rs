// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::optional_modes(&[
            SpellMode {
                text: "Choose no mode.",
                targets: TargetPlan::NONE,
                program: &[],
            },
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
        ])],
    }],
    ..CardRules::EMPTY
};
