pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::Charge), 1)),
            ..ActivationCost::ZERO
        },
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 1, 1)],
    )],
    keywords: Keywords::FLASH,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ColorsSpentKind(CounterKind::Charge),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
