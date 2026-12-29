pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            event: &TriggerCondition::Enters {
                relation: CastRelation::Any,
                other: false,
                predicate: EntryPredicate::kinds(LAND_KIND),
            },
            guard: StepGuard::YourTurn,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
