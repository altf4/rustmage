pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)), 1),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
