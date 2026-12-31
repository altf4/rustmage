pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::MAX_ONE_BLOCKER,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::RENOWN,
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 6),
            Instruction::BecomeRenowned,
        ],
    )],
    ..CardRules::EMPTY
};
