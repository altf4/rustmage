pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OtherControlledCreatureCounterPlaced(CounterKind::PlusOne),
        &[
            Instruction::may(1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    )],
    ..CardRules::EMPTY
};
