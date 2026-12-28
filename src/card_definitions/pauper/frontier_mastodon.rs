pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Expression {
                value: StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
                minimum: Some(1),
                maximum: None,
            },
            amount: EntryCounterAmount::Fixed(1),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
