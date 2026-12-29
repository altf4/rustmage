// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::INDESTRUCTIBLE,
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::DamagedCreatureDies,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
