// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureCountersPlaced { first_only: true },
        &[Instruction::put_counters(
            Subject::Entering,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
