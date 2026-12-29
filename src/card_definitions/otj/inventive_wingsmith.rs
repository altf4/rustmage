pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(StatValue::SourceCounters(CounterKind::Flying), 0),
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
