pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::CHANGELING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::Changeling],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(StatValue::LargestControlledCreatureTypeGroup, 3),
        },
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::scry(1),
        ],
    )],
    ..CardRules::EMPTY
};
