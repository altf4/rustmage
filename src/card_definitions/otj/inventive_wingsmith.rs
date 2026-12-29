pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::SourceCounters(CounterKind::Flying),
                minimum: None,
                maximum: Some(0),
            },
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::NoSpellCastFromOwnHandThisTurn,
                event: &TriggerCondition::YOUR_END_STEP,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Flying,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
