const COUNTERS: StatValue = StatValue::SourceCounters(CounterKind::PlusOne);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: COUNTERS,
                minimum: None,
                maximum: Some(3),
            },
            event: &TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::If {
                guard: StepGuard::Expression {
                    value: COUNTERS,
                    minimum: Some(4),
                    maximum: Some(4),
                },
                skip: 1,
            },
            Instruction::Search(SearchSpec {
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
