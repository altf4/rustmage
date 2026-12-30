pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            3,
        )],
    )],
    ..CardRules::EMPTY
};
