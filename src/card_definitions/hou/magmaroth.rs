pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::MinusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            &[Instruction::RemoveSourceCounterIfAny {
                kind: CounterKind::MinusOne,
                skip: 0,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
