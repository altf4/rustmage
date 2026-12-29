pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::CreaturePowerAtMost(2)),
        &[Instruction::put_counters(
            Subject::Entering,
            CounterKind::PlusOne,
            2,
        )],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
