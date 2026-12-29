pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),

    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Javelin, 1)],
        ..CardExtras::EMPTY
    },

    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::Javelin), 1)),
            ..ActivationCost::TAP
        },
        one(TargetRule::Any),
        &[Instruction::damage(1)],
    )],
    ..CardRules::EMPTY
};
