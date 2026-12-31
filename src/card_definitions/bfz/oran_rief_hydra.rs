pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[
            Instruction::IfEventObjectSubtype {
                subtype: "Forest",
                skip: 2,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
            Instruction::Skip(1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    )],
    ..CardRules::EMPTY
};
