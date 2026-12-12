pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutControlledPermanentCounterBatch(&[
            (
                ControlledPermanentFilter {
                    all_kinds: 1,
                    ..ControlledPermanentFilter::ANY
                },
                CounterKind::PlusOne,
                1,
            ),
            (
                ControlledPermanentFilter {
                    all_kinds: 64,
                    ..ControlledPermanentFilter::ANY
                },
                CounterKind::Loyalty,
                1,
            ),
        ])],
    }],
    ..CardRules::EMPTY
};
