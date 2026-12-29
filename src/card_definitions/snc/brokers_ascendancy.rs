pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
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
