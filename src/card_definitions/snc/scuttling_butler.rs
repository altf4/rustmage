pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            guard: StepGuard::at_least(StatValue::MulticoloredPermanentsYouControl, 2),
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::DOUBLE_STRIKE,
        }],
    )],
    ..CardRules::EMPTY
};
