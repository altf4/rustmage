pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Oil), 1)),
            ..ActivationCost::TAP
        },
        &[Instruction::scry(1)],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
