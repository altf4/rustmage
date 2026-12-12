pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Invitation,
                amount: 1,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::DistinctDeclaredAttackersThisTurn),
                minimum: 2,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::Skip(1),
            Instruction::CreateTokens {
                token: Card(5254),
                amount: 1,
                tapped: false,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Invitation),
                minimum: 3,
                skip: 1,
            },
            Instruction::TransformSource,
        ],
    }],
    ..CardRules::EMPTY
};
