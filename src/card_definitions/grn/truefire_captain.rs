pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::Creature,
                    predicate: &TargetPredicate::Attacking,
                },
                predicate: &TargetPredicate::PowerLessThanSourcePower,
            }),
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDamaged,
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::DamageScaled(AmountValue::DamageReceivedAmount)],
        },
    ],
    ..CardRules::EMPTY
};
