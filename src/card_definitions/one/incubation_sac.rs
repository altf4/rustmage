pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                remove: Some((Some(CounterKind::Oil), 1)),
                ..ActivationCost::mana(generic(4))
            },
            &[Instruction::create_tokens(Card(6682), 1)],
        )
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Oil, 3)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
