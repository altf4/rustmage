pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[
            Instruction::gain_life(1),
            Instruction::IfSubject {
                subject: Subject::Entering,
                filter: CreatureFilter::ANY.with_subtype("Spider"),
                skip: 1,
            },
            Instruction::put_counters(Subject::Entering, CounterKind::PlusOne, 1),
        ],
    )],
    ..CardRules::EMPTY
};
