const COUNTERS: StatValue = StatValue::SourceCounters(CounterKind::PlusOne);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(COUNTERS, 3),
            event: &TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::If {
                guard: StepGuard::exactly(COUNTERS, 4),
                skip: 1,
            },
            Instruction::search(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: false,
            }),
        ],
    }],
    ..CardRules::EMPTY
};
