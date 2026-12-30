pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::Film), 1)),
            ..ActivationCost::mana_and_tap(generic(2))
        },
        one(TargetRule::YOUR_ABILITY),
        &[Instruction::COPY_TARGET_ABILITY],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Film, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
