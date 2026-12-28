// Complete Oracle federation behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DrawRemembered(AmountValue::Divided {
                value: &AmountValue::Stat(StatValue::DistinctControlledCreatureTypesExcept("Borg")),
                divisor: printed_nonzero!(5),
            }),
            Instruction::IfRememberedDrawsBelow {
                minimum: 3,
                skip: 1,
            },
            Instruction::PutCreatureCounters {
                creatures: CreatureSet::YOURS,
                kind: CounterKind::PlusOne,
                amount: 2,
                remember: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
