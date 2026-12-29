pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)), 3),
        },
        &[
            Instruction::grow(Subject::Source, 3, 3),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::HASTE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
