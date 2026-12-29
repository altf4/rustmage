pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            remove: Some((Some(CounterKind::Film), 1)),
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::YOUR_ABILITY),
        &[Instruction::CopyTargetAbility { group: 0 }],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Film, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
