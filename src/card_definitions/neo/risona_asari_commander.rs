pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::SourceCounters(CounterKind::Indestructible),
                    minimum: None,
                    maximum: Some(0),
                },
                event: &TriggerCondition::PlayerDamaged {
                    subject: DamageSubject::Source,
                    combat_only: true,
                    opponent_only: false,
                    one_or_more: false,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Indestructible,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::CombatDamageToController,
            targets: TargetPlan::NONE,
            program: &[Instruction::RemoveCountersOfKind {
                subject: Subject::Source,
                kind: CounterKind::Indestructible,
                amount: AmountValue::Fixed(1),
            }],
        },
    ],
    ..CardRules::EMPTY
};
