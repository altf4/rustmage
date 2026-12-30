pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            remove: Some((Some(CounterKind::Oil), 1)),
            ..ActivationCost::TAP
        },
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 2)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
