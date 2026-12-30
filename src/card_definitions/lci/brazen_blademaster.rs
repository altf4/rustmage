pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::at_least(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)), 2),
            event: &TriggerCondition::SelfAttacks,
        },
        &[Instruction::grow(Subject::Source, 2, 1)],
    )],
    ..CardRules::EMPTY
};
