pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::at_most(
                StatValue::UntappedCount(CountFilter::controlled(LAND_KIND)),
                0,
            ),
        },
        &[Instruction::grow(Subject::Source, 3, 0)],
    )],
    ..CardRules::EMPTY
};
