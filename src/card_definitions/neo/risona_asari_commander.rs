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
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Indestructible,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::CombatDamageToController,
            targets: TargetPlan::NONE,
            program: &[Instruction::RemoveCounter {
                subject: Subject::Source,
                kind: CounterKind::Indestructible,
            }],
        },
    ],
    ..CardRules::EMPTY
};
