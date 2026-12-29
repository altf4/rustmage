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
                event: &TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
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
