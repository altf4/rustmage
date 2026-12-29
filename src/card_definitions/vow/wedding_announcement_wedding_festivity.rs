pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::Invitation, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::DistinctDeclaredAttackersThisTurn),
                minimum: 2,
                skip: 2,
            },
            Instruction::draw(1),
            Instruction::Skip(1),
            Instruction::create_tokens(Card(5254), 1),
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
