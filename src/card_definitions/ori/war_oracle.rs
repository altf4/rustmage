const RENOWN: TriggeredAbility = TriggeredAbility::untargeted(
    TriggerCondition::RENOWN,
    &[
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        Instruction::BecomeRenowned,
    ],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::LIFELINK,
    triggers: &[RENOWN],
    ..CardRules::EMPTY
};
