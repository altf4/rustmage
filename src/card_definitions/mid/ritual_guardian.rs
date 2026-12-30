pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            guard: StepGuard::at_least(StatValue::DistinctControlledCreaturePowers, 3),
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::LIFELINK,
        }],
    )],
    ..CardRules::EMPTY
};
