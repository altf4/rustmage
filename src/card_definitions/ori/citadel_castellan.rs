pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::RENOWN,
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
            Instruction::BecomeRenowned,
        ],
    )],
    ..CardRules::EMPTY
};
