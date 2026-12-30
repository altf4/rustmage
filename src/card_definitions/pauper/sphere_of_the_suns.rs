pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Charge), 1)),
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::any_color(1))],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Charge, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
