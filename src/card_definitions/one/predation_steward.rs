pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                remove: Some((Some(CounterKind::Oil), 1)),
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, 2, 2)],
        )
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Oil, 2)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
