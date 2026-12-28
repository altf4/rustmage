pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::create_tokens(Card::from_catalogue_id(7808), 1),
            Instruction::put_counters(Subject::Source, CounterKind::Bloodline, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::SourceCounters(CounterKind::Bloodline)),
                minimum: 3,
                skip: 2,
            },
            Instruction::RemoveAllSourceCounters(CounterKind::Bloodline),
            Instruction::TransformSource,
        ],
    }],
    ..CardRules::EMPTY
};
