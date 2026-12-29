pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacksAny(&["Vehicle"]),
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Give the attacking Vehicle first strike",
                &[Instruction::GrantKeywords {
                    subject: Subject::Entering,
                    keywords: Keywords::FIRST_STRIKE,
                }],
            ),
            SpellMode::untargeted("Untap Kitsune Ace", &[Instruction::Untap(Subject::Source)]),
        ])],
    )],
    ..CardRules::EMPTY
};
