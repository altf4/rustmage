pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Warrior"),
                    other: true,
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::FIRST_STRIKE,
        }],
    }],
    ..CardRules::EMPTY
};
