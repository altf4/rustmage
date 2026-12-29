pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                4,
            ),
            event: &TriggerCondition::SelfAttacks,
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
