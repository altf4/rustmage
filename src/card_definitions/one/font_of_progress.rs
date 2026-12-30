pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(3)),
        one(TargetRule::PLAYER),
        &[Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::Amount(AmountValue::SourceCounterQuantity(CounterKind::Oil)),
        )],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 2)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
