pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)), 3),
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow(Subject::Source, 3, 3),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::HASTE,
            },
        ],
    }],
    ..CardRules::EMPTY
};
