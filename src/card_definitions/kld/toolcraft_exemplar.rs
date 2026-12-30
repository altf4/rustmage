pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            guard: StepGuard::at_least(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)), 1),
        },
        &[
            Instruction::grow(Subject::Source, 2, 1),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                    3,
                ),
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FIRST_STRIKE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
