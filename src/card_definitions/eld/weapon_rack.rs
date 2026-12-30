pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[Instruction::MoveCountersFromSource {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
            }],
        )
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::PlusOne, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
