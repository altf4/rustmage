// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::YourMainPhase,
            event: &TriggerCondition::SelfCrewsOrSaddles,
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Entering,
            keywords: Keywords::FLYING,
        }],
    )],
    ..CardRules::EMPTY
};
