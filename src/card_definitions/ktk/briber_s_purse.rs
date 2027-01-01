pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::Gem),
        }],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::Gem), 1)),
            ..ActivationCost::mana_and_tap(generic(1))
        },
        one(TargetRule::CREATURE),
        &[Instruction::PreventTargetAttackAndBlockThisTurn],
    )],
    ..CardRules::EMPTY
};
