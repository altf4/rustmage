pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::TRAMPLE,
    enters: Counters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::FirstOtherControlledPermanentCountersAddedThisTurn {
            kind: CounterKind::PlusOne,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
