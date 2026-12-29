pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Threshold {
                value: StepValue::TappedCreatures,
                minimum: Some(2),
                maximum: None,
            },
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::put_group_counters(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
