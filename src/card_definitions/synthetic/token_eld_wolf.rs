pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutControlledPermanentCounterBatch(&[(
            ControlledPermanentFilter {
                subtype: Some("Garruk"),
                ..ControlledPermanentFilter::ANY
            },
            CounterKind::Loyalty,
            1,
        )])],
    }],
    ..CardRules::EMPTY
};
