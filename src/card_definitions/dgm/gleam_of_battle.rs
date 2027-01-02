pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureAttacks,
        &[Instruction::put_counters(
            Subject::Event,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
