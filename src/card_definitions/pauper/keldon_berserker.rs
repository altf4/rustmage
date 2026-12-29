pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::at_most(
                StatValue::UntappedCount(CountFilter::controlled(LAND_KIND)),
                0,
            ),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 3, 0)],
    }],
    ..CardRules::EMPTY
};
