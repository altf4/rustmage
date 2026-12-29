pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::Charge), 1)),
            ..ActivationCost::TAP
        },
        one(TargetRule::PLAYER),
        &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Charge, 2)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
