pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacksAny(&["Vehicle"]),
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Give the attacking Vehicle first strike",
                targets: TargetPlan::NONE,
                program: &[Instruction::GrantKeywords {
                    subject: Subject::Entering,
                    keywords: Keywords::FIRST_STRIKE,
                }],
            },
            SpellMode {
                text: "Untap Kitsune Ace",
                targets: TargetPlan::NONE,
                program: &[Instruction::Untap(Subject::Source)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
